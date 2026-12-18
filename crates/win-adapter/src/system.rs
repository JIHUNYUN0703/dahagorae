use std::{
    ffi::{OsStr, OsString},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        System::{
            Com::CoTaskMemFree,
            SystemInformation::{GetLocalTime, GetSystemDirectoryW},
        },
        UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
    },
    core::PCWSTR,
};

// Existing 0.3 installations can still read backups and use their portable tools.
pub(crate) const LEGACY_DATA_DIR: &str = "Pyeonhajwi";

pub(crate) fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}
pub(crate) fn pc(s: &[u16]) -> PCWSTR {
    debug_assert_eq!(s.last(), Some(&0));
    PCWSTR(s.as_ptr())
}
pub(crate) fn string(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|&u| u == 0).unwrap_or(s.len())])
}
pub(crate) fn system_dir() -> Result<PathBuf, &'static str> {
    let mut buf = [0u16; 1024];
    let len = unsafe { GetSystemDirectoryW(Some(&mut buf)) } as usize;
    if len == 0 || len >= buf.len() {
        return Err("Windows 시스템 경로를 찾을 수 없습니다.");
    }
    Ok(OsString::from_wide(&buf[..len]).into())
}
pub(crate) fn local_dir() -> Result<PathBuf, &'static str> {
    unsafe {
        let s = SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None)
            .map_err(|_| "로컬 앱 데이터 폴더를 찾을 수 없습니다.")?;
        let path = PathBuf::from(OsString::from_wide(s.as_wide()));
        CoTaskMemFree(Some(s.0.cast()));
        if !path.is_absolute() {
            return Err("로컬 경로가 올바르지 않습니다.");
        }
        Ok(path)
    }
}
/// Preserve the theme stored in WebView2 localStorage on upgrades. Fresh
/// installations and PCs with an existing new profile use Tauri's default.
pub fn previous_webview_profile(identifier: &str) -> Option<PathBuf> {
    let root = local_dir().ok()?;
    previous_profile_in(&root, identifier)
}

fn previous_profile_in(root: &Path, identifier: &str) -> Option<PathBuf> {
    if identifier != "app.dahagorae.desktop" || root.join(identifier).join("EBWebView").is_dir() {
        return None;
    }
    let old = root.join("kr.dahagorae.desktop");
    let profile = old.join("EBWebView");
    (local_path(&profile) && profile.is_dir()).then_some(old)
}

pub fn timestamp() -> String {
    let t = unsafe { GetLocalTime() };
    format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

/// Only ordinary local directories (including USB drives). Reject redirects,
/// cloud placeholders and paths that escape the designated backup/tool folder.
pub(crate) fn local_path(path: &Path) -> bool {
    use std::{
        os::windows::fs::MetadataExt,
        path::{Component, Prefix},
    };
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, GetDriveTypeW};
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return false;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return false;
    };
    if parts.next() != Some(Component::RootDir) {
        return false;
    }
    let drive = [letter as u16, 58, 92, 0];
    if !matches!(unsafe { GetDriveTypeW(pc(&drive)) }, 2 | 3 | 6) {
        return false;
    }
    let mut parent = PathBuf::from(OsString::from_wide(&drive[..3]));
    for part in parts {
        let Component::Normal(name) = part else {
            return false;
        };
        parent.push(name);
        match parent.symlink_metadata() {
            Ok(m) if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 => return false,
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_webview_settings_are_reused_without_moving_or_overwriting_them() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let id = "app.dahagorae.desktop";
        let old = root.join("kr.dahagorae.desktop");
        assert_eq!(previous_profile_in(root, id), None);
        std::fs::create_dir_all(old.join("EBWebView")).unwrap();
        assert_eq!(previous_profile_in(root, id), Some(old.clone()));
        assert_eq!(previous_profile_in(root, "app.dahagorae.test"), None);
        assert!(!root.join(id).exists());
        std::fs::create_dir_all(root.join(id).join("EBWebView")).unwrap();
        assert_eq!(previous_profile_in(root, id), None);
        assert!(old.join("EBWebView").is_dir());
    }
}
