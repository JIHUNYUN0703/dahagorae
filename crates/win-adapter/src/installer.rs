//! Apply Windows attachment policy before the caller's final integrity check.
//! Keep the session on one COM thread through the shell launch and process wait.
use crate::{
    recovery::Ticket,
    system::{pc, system_dir, wide},
};
use dahagorae_core::utility::{InstallResult, InstallerReceipt, Restart};
use std::{marker::PhantomData, path::Path};
use windows::{
    Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0},
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            Threading::{GetExitCodeProcess, GetProcessId, INFINITE, WaitForSingleObject},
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

// A declined launch or missing permission is a separate, retryable outcome.
// Keep its next action and classification tied to the same numeric code.
enum Cause {
    Cancelled,
    Denied,
    Restart(Restart),
}

fn classify(code: u32) -> Option<(Cause, &'static str)> {
    Some(match code {
        0x8a150005 | 0x8a15010c | 0x80070642 | 1602 => (
            Cause::Cancelled,
            "설치가 취소됐습니다. 필요할 때 다시 선택하세요.",
        ),
        0x800704c7 | 1223 => (
            Cause::Denied,
            "실행 또는 관리자 승인(UAC)이 취소됐습니다. 승인 창을 확인하세요.",
        ),
        0x8a150019 | 0x80070005 | 0x800702e4 | 5 | 740 => {
            (Cause::Denied, "접근이 거부됐거나 관리자 권한이 필요합니다.")
        }
        0x8a15010a => (
            Cause::Restart(Restart::BeforeInstall),
            "Windows를 다시 시작한 뒤 설치하세요.",
        ),
        0x8a15010b | 1641 => (
            Cause::Restart(Restart::Initiated),
            "설치 프로그램이 다시 시작을 요청했습니다.",
        ),
        _ => return None,
    })
}

pub(crate) fn advice(code: u32) -> Option<&'static str> {
    classify(code).map(|(_, hint)| hint)
}

pub(crate) const PENDING_RESTART: u32 = 0x8a150109;

/// Called in the process waiter, before it can release the installer lock.
/// A late return must survive even when its join handle was detached.
pub(crate) fn record_exit(receipt: &InstallerReceipt, code: u32) -> bool {
    let reboot = matches!(code, 3010 | PENDING_RESTART)
        || matches!(classify(code), Some((Cause::Restart(_), _)));
    receipt.record(code, reboot);
    reboot
}

pub(crate) fn failure(code: u32, message: String) -> InstallResult {
    match classify(code) {
        Some((Cause::Cancelled, _)) => InstallResult::Dismissed(message),
        Some((Cause::Denied, _)) => InstallResult::Denied(message),
        Some((Cause::Restart(reason), _)) => InstallResult::Reboot(reason, message),
        None => InstallResult::Failed(message),
    }
}

pub(crate) fn unverified(message: String, reboot: bool) -> InstallResult {
    if reboot {
        InstallResult::Reboot(Restart::PendingVerification, message)
    } else {
        InstallResult::Unconfirmed(message)
    }
}

pub(crate) enum Options {
    Interactive,
    BandisoftSilent,
}

#[derive(Debug)]
pub(crate) enum LaunchError {
    Blocked(u32),
    Protection(&'static str),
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
    pub(crate) fn launch(
        &self,
        receipt: &InstallerReceipt,
        ticket: &Ticket,
    ) -> Result<u32, LaunchError> {
        let mut info = self.info();
        unsafe { ShellExecuteExW(&mut info) }
            .map_err(|e| LaunchError::Blocked(e.code().0 as u32))?;
        let process = info.hProcess;
        if process.is_invalid() {
            return Err(LaunchError::Unknown);
        }
        ticket.started(unsafe { GetProcessId(process) });
        let mut code = 0;
        let finished = unsafe {
            let ok = WaitForSingleObject(process, INFINITE) == WAIT_OBJECT_0
                && GetExitCodeProcess(process, &mut code).is_ok();
            let _ = CloseHandle(process);
            ok
        };
        if !finished {
            return Err(LaunchError::Unknown);
        }
        ticket.exited(record_exit(receipt, code));
        Ok(code)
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
