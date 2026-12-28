//! Recovery only reads local evidence. No command, URL or path is taken
//! from a journal and no package manager is invoked by these probes.
use super::{Entry, Evidence, Process, now};
use crate::{office, portable, registry, winget};
use dahagorae_core::utility::{App, Section, Source};
use std::sync::OnceLock;
use windows::Win32::{
    Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, FILETIME, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        SystemInformation::GetTickCount64,
        Threading::{
            GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
            WaitForSingleObject,
        },
    },
};
use wmi::{Variant, WMIConnection};

pub(super) struct Windows;

fn boot_stamp() -> Option<String> {
    let connection = WMIConnection::with_namespace_path(r"ROOT\CIMV2").ok()?;
    let query = "SELECT LastBootUpTime FROM Win32_OperatingSystem";
    let object = connection.exec_query(query).ok()?.next()?.ok()?;
    let Variant::String(value) = object.get_property("LastBootUpTime").ok()? else {
        return None;
    };
    let stamp = value.get(..14)?;
    stamp
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| stamp.to_owned())
}

// Process creation time disambiguates a reused PID. Access denied is not an exit.
pub(super) fn process(pid: u32) -> Option<Process> {
    let mut start = FILETIME::default();
    let mut end = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe {
        let handle = match OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            false,
            pid,
        ) {
            Ok(handle) => handle,
            Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => {
                return Some(Process::Exited);
            }
            Err(_) => return None,
        };
        let result = GetProcessTimes(handle, &mut start, &mut end, &mut kernel, &mut user);
        let status = WaitForSingleObject(handle, 0);
        let _ = CloseHandle(handle);
        match status {
            WAIT_OBJECT_0 => return Some(Process::Exited),
            WAIT_TIMEOUT => result.ok()?,
            _ => return None,
        }
    }
    Some(Process::Running(
        (u64::from(start.dwHighDateTime) << 32) | u64::from(start.dwLowDateTime),
    ))
}

fn cached_boot(cache: &OnceLock<String>, query: impl FnOnce() -> Option<String>) -> Option<String> {
    if let Some(stamp) = cache.get() {
        return Some(stamp.clone());
    }
    // A successful stamp is stable for this process. A WMI failure is not.
    let stamp = query()?;
    Some(cache.get_or_init(|| stamp).clone())
}

impl Evidence for Windows {
    fn boot(&self) -> Option<String> {
        static BOOT: OnceLock<String> = OnceLock::new();
        cached_boot(&BOOT, boot_stamp)
    }

    fn restarted(&self, entry: &Entry) -> Option<bool> {
        let changed = entry.boot.as_ref()? != &self.boot()?;
        // A clock/time-zone adjustment alone must not look like a reboot.
        let elapsed = now().ok()?.checked_sub(entry.started)?;
        Some(changed && elapsed >= unsafe { GetTickCount64() })
    }

    fn process(&self, pid: u32) -> Option<Process> {
        process(pid)
    }

    fn installed(&self, app: &App) -> Option<String> {
        match app.source {
            Source::IeumOffice => office::local_status().installed,
            Source::Direct => portable::installed_version(app),
            Source::Winget if app.section == Section::Custom => None,
            Source::Winget => {
                registry::confirmed_registration(|name| winget::registered_name(app, name))
                    .ok()??
                    .version
                    .filter(|s| winget::valid_version(s))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc01_boot_query_retries_failures_and_caches_only_the_first_success() {
        let cache = OnceLock::new();
        assert_eq!(cached_boot(&cache, || None), None);
        assert_eq!(cached_boot(&cache, || None), None);
        let stamp = "20261222093000";
        assert_eq!(
            cached_boot(&cache, || Some(stamp.into())).as_deref(),
            Some(stamp)
        );
        assert_eq!(
            cached_boot(&cache, || panic!("timestamp already known")).as_deref(),
            Some(stamp)
        );
    }
}
