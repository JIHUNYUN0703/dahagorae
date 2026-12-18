//! Apply Windows attachment policy before the caller's final integrity check.
//! Keep the session on one COM thread through the shell launch and process wait.
use crate::system::{pc, system_dir, wide};
use std::{marker::PhantomData, path::Path};
use windows::{
    Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0},
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
        },
        UI::{
            Shell::{
                AttachmentServices, IAttachmentExecute, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS,
                SHELLEXECUTEINFOW, ShellExecuteExW,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{PCWSTR, w},
};

pub(crate) enum Options {
    Interactive,
    BandisoftSilent,
}

#[derive(Debug)]
pub(crate) enum LaunchError {
    Blocked(u32),
    Unknown,
}

pub(crate) struct Setup {
    filename: Vec<u16>,
    cwd: Vec<u16>,
    options: Options,
    _apartment: PhantomData<*mut ()>,
}

impl Drop for Setup {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

impl Setup {
    pub(crate) fn prepare(
        path: &Path,
        source: &str,
        options: Options,
    ) -> Result<Self, &'static str> {
        const BLOCKED: &str = "Windows 다운로드 보안 정책을 적용하지 못했거나 파일이 차단됐습니다.";
        let filename = wide(path);
        let cwd = wide(system_dir()?);
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(|_| BLOCKED)?;
        let setup = Self {
            filename,
            cwd,
            options,
            _apartment: PhantomData,
        };
        let mark = || -> windows::core::Result<()> {
            unsafe {
                let attachment: IAttachmentExecute =
                    CoCreateInstance(&AttachmentServices, None, CLSCTX_INPROC_SERVER)?;
                attachment.SetLocalPath(pc(&setup.filename))?;
                attachment.SetSource(pc(&wide(source)))?;
                attachment.Save()
            }
        };
        mark().map_err(|_| BLOCKED)?;
        Ok(setup)
    }

    fn info(&self) -> SHELLEXECUTEINFOW {
        SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            lpVerb: w!("open"),
            lpFile: pc(&self.filename),
            lpDirectory: pc(&self.cwd),
            lpParameters: match self.options {
                Options::Interactive => PCWSTR::null(),
                Options::BandisoftSilent => w!("/S"),
            },
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        }
    }

    // The installer manifest decides whether UAC is required. Never suppress
    // shell security prompts or pass an IPC-supplied verb or command line.
    pub(crate) fn launch(&self) -> Result<u32, LaunchError> {
        let mut info = self.info();
        unsafe { ShellExecuteExW(&mut info) }
            .map_err(|e| LaunchError::Blocked(e.code().0 as u32))?;
        let process = info.hProcess;
        if process.is_invalid() {
            return Err(LaunchError::Unknown);
        }
        let mut code = 0;
        let finished = unsafe {
            let ok = WaitForSingleObject(process, INFINITE) == WAIT_OBJECT_0
                && GetExitCodeProcess(process, &mut code).is_ok();
            let _ = CloseHandle(process);
            ok
        };
        finished.then_some(code).ok_or(LaunchError::Unknown)
    }

    #[cfg(test)]
    pub(crate) fn check_plan(&self, path: &Path, args: Option<&str>) {
        use std::os::windows::ffi::OsStrExt;
        let info = self.info();
        unsafe {
            assert_eq!(info.lpVerb.to_string().unwrap(), "open");
            assert_eq!(
                info.lpFile.as_wide(),
                path.as_os_str().encode_wide().collect::<Vec<_>>()
            );
            assert_eq!(
                info.lpDirectory.to_string().unwrap(),
                system_dir().unwrap().to_str().unwrap()
            );
            assert_eq!(
                (!info.lpParameters.is_null())
                    .then(|| info.lpParameters.to_string().unwrap())
                    .as_deref(),
                args
            );
        }
    }
}
