use crate::{
    portable,
    system::{pc, system_dir, wide},
};
use dahagorae_core::drivers::DriverLink;
use serde::Deserialize;
use windows::{
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    core::{PCWSTR, w},
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Shortcut {
    Devices,
    Display,
    Disk,
    Tools,
    AppInstaller,
    IeumOffice,
    Whale,
    BandiView,
    Bandizip,
}

pub fn open(target: Shortcut) -> Result<(), &'static str> {
    let system = system_dir()?;
    let (file, args) = destination(target, &system)?;
    launch(&file, args.as_deref(), &wide(system))
}

// Resolve the closed list separately so the UI-to-URL mapping can be tested
// without launching a browser. No destination comes from an installer log.
fn destination(
    target: Shortcut,
    system: &std::path::Path,
) -> Result<(Vec<u16>, Option<Vec<u16>>), &'static str> {
    let mut args = None;
    let file = match target {
        Shortcut::Devices | Shortcut::Disk => {
            let msc = if matches!(target, Shortcut::Disk) {
                "diskmgmt.msc"
            } else {
                "devmgmt.msc"
            };
            args = Some(wide(format!("\"{}\"", system.join(msc).display())));
            wide(system.join("mmc.exe"))
        }
        Shortcut::Display => wide("ms-settings:display"),
        Shortcut::IeumOffice => wide("https://ieumoffice.com/"),
        Shortcut::Whale => wide("https://whale.naver.com/download/"),
        Shortcut::BandiView => wide("https://kr.bandisoft.com/bandiview/"),
        Shortcut::Bandizip => wide("https://kr.bandisoft.com/bandizip/"),
        Shortcut::Tools => {
            let path = portable::directory().map_err(|_| "도구 폴더를 확인할 수 없습니다.")?;
            if !path.is_dir() {
                return Err("포터블 도구 설치 후 폴더가 만들어집니다.");
            }
            wide(path)
        }
        Shortcut::AppInstaller => wide("ms-windows-store://pdp/?ProductId=9NBLGGH4NNS1"),
    };
    Ok((file, args))
}
pub fn open_driver(target: &DriverLink) -> Result<(), &'static str> {
    let url = reqwest::Url::parse(target.url()).map_err(|_| "공식 주소를 확인할 수 없습니다.")?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || !matches!(
            url.host_str(),
            Some("www.nvidia.com" | "www.amd.com" | "www.intel.co.kr")
        )
    {
        return Err("공식 주소를 확인할 수 없습니다.");
    }
    launch(&wide(url.as_str()), None, &wide(system_dir()?))
        .map_err(|_| "기본 브라우저에서 드라이버 페이지를 열 수 없습니다.")
}
fn launch(file: &[u16], args: Option<&[u16]>, cwd: &[u16]) -> Result<(), &'static str> {
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            pc(file),
            args.map_or(PCWSTR::null(), pc),
            pc(cwd),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        Err("Windows 도구를 열 수 없습니다.")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_shortcuts_are_product_pages_without_arguments() {
        for (tool, page) in [
            ("bandiView", "https://kr.bandisoft.com/bandiview/"),
            ("bandizip", "https://kr.bandisoft.com/bandizip/"),
            ("whale", "https://whale.naver.com/download/"),
        ] {
            let shortcut: Shortcut = serde_json::from_value(serde_json::json!(tool)).unwrap();
            let (url, args) = destination(shortcut, std::path::Path::new("")).unwrap();
            assert_eq!(url, wide(page));
            assert!(args.is_none());
        }
        for arbitrary in [
            "https://example.invalid/setup.exe",
            "bandiView --force",
            "Bandisoft.BandiView",
        ] {
            assert!(serde_json::from_value::<Shortcut>(serde_json::json!(arbitrary)).is_err());
        }
    }
}
