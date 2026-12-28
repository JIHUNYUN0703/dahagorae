use crate::system::{pc, wide};
use dahagorae_core::settings::{Kind, Setting, Value, find};
use windows::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::*,
};
use windows::core::{PCWSTR, PWSTR};

fn registry_value(root: HKEY, path: &str, name: &str, kind: Kind) -> Value {
    let (path, name) = (wide(path), wide(name));
    let mut data = [0u16; 512];
    let mut size = size_of_val(&data) as u32;
    let mut actual = REG_VALUE_TYPE::default();
    let flags = if kind == Kind::Dword {
        RRF_RT_REG_DWORD
    } else {
        RRF_RT_REG_SZ
    };
    let status = unsafe {
        RegGetValueW(
            root,
            pc(&path),
            pc(&name),
            flags | RRF_NOEXPAND,
            Some(&mut actual),
            Some(data.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Value::missing();
    }
    if status != ERROR_SUCCESS || size as usize > size_of_val(&data) {
        return Value::unknown();
    }
    if actual == REG_DWORD && kind == Kind::Dword && size == 4 {
        return Value::dword(data[0] as u32 | ((data[1] as u32) << 16));
    }
    if actual == REG_SZ && kind == Kind::Text && size >= 2 && size.is_multiple_of(2) {
        let len = size as usize / 2 - 1;
        if data[len] == 0
            && !data[..len].contains(&0)
            && let Ok(text) = String::from_utf16(&data[..len])
        {
            return Value::text(text);
        }
    }
    Value::unknown()
}

pub(crate) fn hardware_text(key: &str, name: &str) -> Option<String> {
    let path = format!(r"HARDWARE\DESCRIPTION\System\{key}");
    registry_value(HKEY_LOCAL_MACHINE, &path, name, Kind::Text).data
}
pub(crate) fn secure_boot() -> Option<u32> {
    registry_value(
        HKEY_LOCAL_MACHINE,
        r"SYSTEM\CurrentControlSet\Control\SecureBoot\State",
        "UEFISecureBootEnabled",
        Kind::Dword,
    )
    .as_dword()
}

pub(crate) fn read(s: &Setting) -> Value {
    registry_value(HKEY_CURRENT_USER, s.path, s.name, s.kind)
}

struct RegKey(HKEY);
impl Drop for RegKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

pub(crate) struct Registration {
    pub version: Option<String>,
}

impl Registration {
    pub(crate) fn read(mut value: impl FnMut(&str) -> Value) -> Result<Self, &'static str> {
        // InstallLocation is optional. A listed directory which no longer
        // exists makes this registration inconclusive, not a fresh install.
        const LOCATION: &str = "Windows에 등록된 설치 폴더를 확인하지 못했습니다. 설치된 앱과 실제 설치 위치를 확인하세요.";
        let folder = value("InstallLocation");
        if folder.kind == Kind::Unknown {
            return Err(LOCATION);
        }
        if let Some(location) = folder.data {
            let path = std::path::Path::new(location.trim().trim_matches('"'));
            if !path.as_os_str().is_empty() && (!crate::system::local_path(path) || !path.is_dir())
            {
                return Err(LOCATION);
            }
        }
        Ok(Self {
            version: value("DisplayVersion").data,
        })
    }
}

/// Local evidence can veto a fresh install or a stale WinGet result.
pub(crate) fn registered_app(
    matches: impl Fn(&str) -> bool,
) -> Result<Option<Registration>, &'static str> {
    registrations(matches, false)
}

/// An installer verified solely through registration requires a complete
/// lookup. An unreadable display name is not evidence of absence.
pub(crate) fn confirmed_registration(
    matches: impl Fn(&str) -> bool,
) -> Result<Option<Registration>, &'static str> {
    registrations(matches, true)
}

fn registrations(
    matches: impl Fn(&str) -> bool,
    strict: bool,
) -> Result<Option<Registration>, &'static str> {
    use windows::Win32::Foundation::ERROR_NO_MORE_ITEMS;
    const ERROR: &str = "Windows 설치 목록을 읽을 수 없어 중복 설치를 방지하기 위해 제외했습니다.";
    let mut found: Option<Registration> = None;
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for path in [
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        ] {
            let key = wide(path);
            let mut handle = HKEY::default();
            let status = unsafe {
                RegOpenKeyExW(
                    hive,
                    pc(&key),
                    None,
                    KEY_ENUMERATE_SUB_KEYS | KEY_QUERY_VALUE,
                    &mut handle,
                )
            };
            if status == ERROR_FILE_NOT_FOUND {
                continue;
            }
            status.ok().map_err(|_| ERROR)?;
            let root = RegKey(handle);
            let mut index = 0;
            loop {
                let mut name = [0u16; 256];
                let mut len = name.len() as u32;
                let status = unsafe {
                    RegEnumKeyExW(
                        root.0,
                        index,
                        Some(PWSTR(name.as_mut_ptr())),
                        &mut len,
                        None,
                        None,
                        None,
                        None,
                    )
                };
                if status == ERROR_NO_MORE_ITEMS {
                    break;
                }
                if status != ERROR_SUCCESS || index >= 16384 {
                    return Err(ERROR);
                }
                index += 1;
                let Ok(child) = String::from_utf16(&name[..len as usize]) else {
                    if strict {
                        return Err(ERROR);
                    }
                    continue;
                };
                let display = registry_value(root.0, &child, "DisplayName", Kind::Text);
                if strict && display.kind == Kind::Unknown {
                    return Err(ERROR);
                }
                let Some(display) = display.data else {
                    continue;
                };
                if matches(display.trim()) {
                    let entry = Registration::read(|field| {
                        registry_value(root.0, &child, field, Kind::Text)
                    })?;
                    if found
                        .as_ref()
                        .is_some_and(|previous| previous.version != entry.version)
                    {
                        return Ok(Some(Registration { version: None }));
                    }
                    found = Some(entry);
                }
            }
        }
    }
    Ok(found)
}

pub(crate) fn write(id: &str, expected: &Value, value: &Value) -> Result<(), &'static str> {
    const ERROR: &str = "Windows 설정 쓰기 또는 재확인에 실패했습니다.";
    let s = find(id).ok_or(ERROR)?;
    if !s.valid(expected) || !s.valid(value) || &read(s) != expected {
        return Err(ERROR);
    }
    {
        let (path, name) = (wide(s.path), wide(s.name));
        let mut handle = HKEY::default();
        let status = unsafe {
            if value.kind == Kind::Missing {
                RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    pc(&path),
                    None,
                    KEY_SET_VALUE,
                    &mut handle,
                )
            } else {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    pc(&path),
                    None,
                    PCWSTR::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_SET_VALUE,
                    None,
                    &mut handle,
                    None,
                )
            }
        };
        status.ok().map_err(|_| ERROR)?;
        let key = RegKey(handle);
        let written = match value.kind {
            Kind::Missing => unsafe { RegDeleteValueW(key.0, pc(&name)) },
            Kind::Dword => {
                let bytes = value.as_dword().ok_or(ERROR)?.to_le_bytes();
                unsafe { RegSetValueExW(key.0, pc(&name), None, REG_DWORD, Some(&bytes)) }
            }
            _ => return Err(ERROR),
        };
        written.ok().map_err(|_| ERROR)?;
    }
    if &read(s) != value {
        return Err(ERROR);
    }
    Ok(())
}
