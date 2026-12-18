use crate::system::{pc, wide};
use std::{
    ffi::c_void,
    fs::{File, OpenOptions},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::Path,
};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND},
        Security::{
            Cryptography::{
                CERT_NAME_ATTR_TYPE, CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW,
                szOID_COMMON_NAME, szOID_ORGANIZATION_NAME,
            },
            WinTrust::*,
        },
        Storage::FileSystem::{
            GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FFI_SIGNATURE, VS_FIXEDFILEINFO,
            VerQueryValueW,
        },
    },
    core::{PCSTR, PCWSTR, w},
};

fn version_data(path: PCWSTR) -> Option<Vec<u32>> {
    unsafe {
        let size = GetFileVersionInfoSizeW(path, None);
        if size == 0 || size > 4_194_304 {
            return None;
        }
        let mut bytes = vec![0u32; (size as usize).div_ceil(4)];
        GetFileVersionInfoW(path, None, size, bytes.as_mut_ptr().cast()).ok()?;
        Some(bytes)
    }
}

fn file_version(bytes: &[u32]) -> Option<[u32; 4]> {
    unsafe {
        let mut ptr = std::ptr::null_mut::<c_void>();
        let mut len = 0;
        if !VerQueryValueW(bytes.as_ptr().cast(), w!("\\"), &mut ptr, &mut len).as_bool()
            || ptr.is_null()
            || (len as usize) < size_of::<VS_FIXEDFILEINFO>()
        {
            return None;
        }
        let info = ptr.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        if info.dwSignature != VS_FFI_SIGNATURE as u32 {
            return None;
        }
        let (hi, lo) = (info.dwFileVersionMS, info.dwFileVersionLS);
        Some([hi >> 16, hi & 65535, lo >> 16, lo & 65535])
    }
}

// Read the leaf from the same provider state WinVerifyTrust just verified.
unsafe fn publisher(state: HANDLE, attribute: Option<PCSTR>) -> Option<String> {
    unsafe {
        let data = WTHelperProvDataFromStateData(state);
        if data.is_null() {
            return None;
        }
        let signer = WTHelperGetProvSignerFromChain(data, 0, false, 0);
        if signer.is_null() {
            return None;
        }
        let cert = WTHelperGetProvCertFromChain(signer, 0).as_ref()?.pCert;
        if cert.is_null() {
            return None;
        }
        let mut name = [0u16; 512];
        let n = CertGetNameStringW(
            cert,
            if attribute.is_some() {
                CERT_NAME_ATTR_TYPE
            } else {
                CERT_NAME_SIMPLE_DISPLAY_TYPE
            },
            0,
            attribute.map(|oid| oid.0.cast()),
            Some(&mut name),
        );
        if n <= 1 || n as usize >= name.len() {
            return None;
        }
        let value = &name[..n as usize - 1];
        if value.contains(&0) {
            return None;
        }
        String::from_utf16(value).ok()
    }
}

enum Publisher<'a> {
    Display(&'a str),
    Company(&'a str),
}

fn trust_result(
    status: i32,
    expected: Publisher<'_>,
    name: impl Fn(Option<PCSTR>) -> Option<String>,
) -> Result<(), String> {
    // WinVerifyTrust returns a LONG, not an HRESULT. Only zero means valid.
    if status != 0 {
        return Err(format!("Windows 디지털 서명 확인 실패 · 0x{status:08X}"));
    }
    let matches = match expected {
        Publisher::Display(value) => name(None).as_deref() == Some(value),
        Publisher::Company(value) => {
            name(Some(szOID_COMMON_NAME)).as_deref() == Some(value)
                && name(Some(szOID_ORGANIZATION_NAME)).as_deref() == Some(value)
        }
    };
    if !matches {
        return Err("공식 배포자와 파일 서명이 일치하지 않습니다.".into());
    }
    Ok(())
}

fn verify(path: PCWSTR, file: &File, expected: Publisher<'_>) -> Result<(), String> {
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path,
        hFile: HANDLE(file.as_raw_handle()),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT | WTD_DISABLE_MD2_MD4,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let hwnd = HWND((-1isize) as *mut _);
    let status = unsafe { WinVerifyTrust(hwnd, &mut action, (&raw mut data).cast()) };
    let result = trust_result(status, expected, |oid| unsafe {
        publisher(data.hWVTStateData, oid)
    });
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(hwnd, &mut action, (&raw mut data).cast());
    }
    result
}

pub(crate) fn verified_version(path: &Path, expected: &str) -> Result<[u32; 4], String> {
    let file = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(path)
        .map_err(|_| "서명 확인용 파일을 열 수 없습니다.")?;
    let path = wide(path);
    verify(pc(&path), &file, Publisher::Display(expected))?;
    version_data(pc(&path))
        .and_then(|data| file_version(&data))
        .ok_or_else(|| "파일 버전을 확인할 수 없습니다.".into())
}

// These values come from the signed version resource. The caller holds the
// same read-only handle (no sharing for writes or deletes) through launch.
pub(crate) struct InstallerInfo {
    pub version: [u32; 4],
    pub description: String,
    pub company: String,
}

fn resource_string(data: &[u32], field: PCWSTR) -> Option<String> {
    let mut ptr = std::ptr::null_mut::<c_void>();
    let mut len = 0;
    unsafe {
        if !VerQueryValueW(data.as_ptr().cast(), field, &mut ptr, &mut len).as_bool()
            || ptr.is_null()
            || !(2..=512).contains(&len)
        {
            return None;
        }
        let text = std::slice::from_raw_parts(ptr.cast::<u16>(), len as usize);
        let value = text.strip_suffix(&[0])?;
        if value.contains(&0) {
            return None;
        }
        String::from_utf16(value).ok()
    }
}

pub(crate) fn verified_installer(
    path: &Path,
    file: &File,
    company: &str,
) -> Result<InstallerInfo, String> {
    const ERROR: &str = "설치 파일의 제품과 버전을 확인할 수 없습니다.";
    let path = wide(path);
    verify(pc(&path), file, Publisher::Company(company))?;
    let data = version_data(pc(&path)).ok_or(ERROR)?;
    Ok(InstallerInfo {
        version: file_version(&data).ok_or(ERROR)?,
        description: resource_string(&data, w!("\\StringFileInfo\\04090000\\FileDescription"))
            .ok_or(ERROR)?,
        company: resource_string(&data, w!("\\StringFileInfo\\04090000\\CompanyName"))
            .ok_or(ERROR)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const COMPANY: &str = "Bandisoft International Inc.";

    #[test]
    fn only_windows_success_and_exact_leaf_cn_and_organization_are_accepted() {
        let check = |cn: Option<&str>, org: Option<&str>| {
            trust_result(0, Publisher::Company(COMPANY), |attr| {
                let oid = unsafe { attr.unwrap().to_string().unwrap() };
                match oid.as_str() {
                    "2.5.4.3" => cn.map(str::to_owned),
                    "2.5.4.10" => org.map(str::to_owned),
                    _ => panic!("unexpected certificate attribute"),
                }
            })
        };
        assert!(check(Some(COMPANY), Some(COMPANY)).is_ok());
        for wrong in [
            None,
            Some("Bandisoft"),
            Some("Bandisoft International Inc. Test"),
            Some("Other Ltd."),
        ] {
            assert!(check(wrong, Some(COMPANY)).is_err());
            assert!(check(Some(COMPANY), wrong).is_err());
        }
        for status in [
            1,
            0x800b0100u32 as i32,
            0x80096010u32 as i32,
            0x800b010cu32 as i32,
        ] {
            let error = trust_result(status, Publisher::Company(COMPANY), |_| {
                panic!("untrusted leaf")
            })
            .unwrap_err();
            assert!(error.contains(&format!("0x{status:08X}")));
        }
    }
}
