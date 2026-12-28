//! Durable, per-user veto on duplicate installs. Queue history remains in memory.
mod storage;
mod windows;
use crate::{
    system::local_dir,
    winget::{valid_version, version_order},
};
use ::windows::Win32::System::Com::CoCreateGuid;
use dahagorae_core::utility::{Action, App, Availability, Catalog, InstallResult, State};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use storage::Locked;
use windows::Windows;

const ERROR: &str = "설치 보호 기록을 읽거나 저장할 수 없습니다. 로컬 앱 데이터 폴더의 권한과 여유 공간을 확인하세요.";
const BUSY: &str = "이전 설치가 진행 중이거나 설치 기록을 사용 중입니다. 설치 창이 닫힌 뒤 설치 상태를 다시 확인하세요.";
const BLOCKED: &str = "이전 설치 작업이 보류 중입니다. 설치 상태를 다시 확인하세요.";
const STALE: &str = "설치 상태가 변경됐습니다. 다시 확인하세요.";

fn now() -> Result<u64, &'static str> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .map_err(|_| ERROR)
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
enum Stage {
    Starting,
    Running { pid: u32, created: u64 },
    Exited,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Entry {
    id: String,
    action: Action,
    #[serde(deserialize_with = "Option::deserialize")]
    before: Option<String>,
    target: String,
    started: u64,
    attempt: String,
    #[serde(deserialize_with = "Option::deserialize")]
    boot: Option<String>,
    stage: Stage,
    reboot: bool,
}

impl Entry {
    fn valid(&self) -> bool {
        (1..=128).contains(&self.id.len())
            && self.id.split('.').all(|s| {
                s.starts_with(|c: char| c.is_ascii_alphanumeric())
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_+".contains(&b))
            })
            && self.attempt.len() == 32
            && self.attempt.bytes().all(|b| b.is_ascii_hexdigit())
            && self.started != 0
            && self
                .boot
                .as_ref()
                .is_none_or(|s| s.len() == 14 && s.bytes().all(|b| b.is_ascii_digit()))
            && valid_version(&self.target)
            && match (self.action, &self.before) {
                (Action::Install, None) => true,
                (Action::Upgrade, Some(v)) => valid_version(v),
                _ => false,
            }
            && !matches!(
                self.stage,
                Stage::Running { pid: 0, .. } | Stage::Running { created: 0, .. }
            )
    }

    fn matches(&self, id: &str) -> bool {
        self.id.eq_ignore_ascii_case(id)
    }

    fn running(&self, evidence: &dyn Evidence) -> bool {
        let Stage::Running { pid, created } = self.stage else {
            return false;
        };
        matches!(evidence.process(pid), Some(Process::Running(actual)) if actual == created)
    }

    fn reached(&self, version: &str) -> bool {
        version_order(version, &self.target).is_some_and(|o| o.is_ge())
            && self.before.as_deref().is_none_or(|old| {
                // For opaque versions require an exact target distinct from before.
                version_order(version, old)
                    .map_or(version == self.target && version != old, |o| o.is_gt())
            })
    }
}

enum Process {
    Running(u64),
    Exited,
}

trait Evidence {
    fn boot(&self) -> Option<String>;
    fn restarted(&self, entry: &Entry) -> Option<bool>;
    fn process(&self, pid: u32) -> Option<Process>;
    fn installed(&self, app: &App) -> Option<String>;
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hold {
    pub id: String,
    pub running: bool,
    pub reboot: bool,
    exit_unconfirmed: bool,
    installed: Option<String>,
    release_token: Option<String>,
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub items: Vec<Hold>,
    pub error: Option<&'static str>,
    reset_token: Option<String>,
}

impl From<&'static str> for Report {
    fn from(error: &'static str) -> Self {
        Self {
            error: Some(error),
            ..Self::default()
        }
    }
}

impl Report {
    pub fn blocked(&self, id: &str) -> bool {
        self.error.is_some() || self.items.iter().any(|e| e.id.eq_ignore_ascii_case(id))
    }
    pub fn check(&self, ids: &[String]) -> Result<(), &'static str> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if self.items.iter().any(|h| h.running) {
            return Err(BUSY);
        }
        if ids.iter().any(|id| self.blocked(id)) {
            return Err(BLOCKED);
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct Recovery {
    directory: Option<PathBuf>,
    evidence: Arc<dyn Evidence + Send + Sync>,
}

impl Recovery {
    pub fn local() -> Self {
        Self {
            directory: local_dir()
                .ok()
                .map(|dir| dir.join(r"Dahagorae\install-state")),
            evidence: Arc::new(Windows),
        }
    }

    fn open(&self, create: bool, reset: Option<&str>) -> Result<Option<Locked>, Report> {
        Locked::open(self.directory.as_deref().ok_or(ERROR)?, create, reset)
    }

    pub fn review(&self, catalog: &Catalog, scanned: &[Availability]) -> Report {
        self.review_with(catalog, scanned, None)
            .unwrap_or_else(|report| report)
    }

    pub fn release(
        &self,
        catalog: &Catalog,
        token: &str,
        confirmed: bool,
    ) -> Result<Report, &'static str> {
        if !confirmed || token.is_empty() {
            return Err("설치 창 종료와 설치 상태를 먼저 확인하세요.");
        }
        self.review_with(catalog, &[], Some(token))
            .map_err(|r| r.error.unwrap_or(STALE))
    }

    fn review_with(
        &self,
        catalog: &Catalog,
        scanned: &[Availability],
        release: Option<&str>,
    ) -> Result<Report, Report> {
        let Some(mut store) = self.open(false, release)? else {
            return if release.is_some() {
                Err(STALE.into())
            } else {
                Ok(Report::default())
            };
        };
        let mut report = Report::default();
        let count = store.entries.len();
        let mut released = store.reset;
        store.entries.retain(|entry| {
            let exit_recorded = matches!(entry.stage, Stage::Exited);
            let restart = if exit_recorded && !entry.reboot {
                None
            } else {
                self.evidence.restarted(entry)
            };
            let running = entry.running(self.evidence.as_ref());
            // A vanished or reused PID cannot distinguish exit 0 from a lost
            // 3010. Only a durable exit or a confirmed reboot resolves that gap.
            let finished = exit_recorded || restart == Some(true);
            let reboot = entry.reboot && restart != Some(true);
            let app = catalog.iter().find(|app| entry.matches(&app.id));
            // Only live, catalog-bound evidence may verify a version. The
            // journal never authorizes an external launch, even for custom IDs.
            let installed = app.and_then(|app| {
                scanned
                    .iter()
                    .find(|a| {
                        a.id == app.id && matches!(a.state, State::Installed | State::Current)
                    })
                    .and_then(|a| a.installed.clone())
                    .or_else(|| self.evidence.installed(app))
            });
            let can_release = !running && !(entry.reboot && restart == Some(false));
            if release == Some(&entry.attempt) && can_release {
                released = true;
                return false;
            }
            if finished
                && !running
                && !reboot
                && installed.as_deref().is_some_and(|v| entry.reached(v))
            {
                return false;
            }
            report.items.push(Hold {
                id: app.map_or_else(|| entry.id.clone(), |a| a.id.clone()),
                running,
                reboot,
                exit_unconfirmed: !running && !finished,
                installed,
                release_token: can_release.then(|| entry.attempt.clone()),
            });
            true
        });
        if release.is_some() && !released {
            return Err(STALE.into());
        }
        if store.entries.len() != count {
            store.save()?;
        }
        Ok(report)
    }

    pub(crate) fn begin(
        &self,
        app: &App,
        action: Action,
        before: &Availability,
    ) -> Result<Ticket, &'static str> {
        let mut store = self
            .open(true, None)
            .map_err(|report| report.error.unwrap_or(ERROR))?
            .ok_or(ERROR)?;
        if store.entries.iter().any(|e| e.matches(&app.id)) {
            return Err(BLOCKED);
        }
        if store
            .entries
            .iter()
            .any(|entry| entry.running(self.evidence.as_ref()))
        {
            return Err(BUSY);
        }
        let attempt = unsafe { CoCreateGuid() }.map_err(|_| ERROR)?.to_u128();
        let target = app
            .target_version
            .or(before.latest.as_deref())
            .ok_or(ERROR)?;
        store.entries.push(Entry {
            id: app.id.clone(),
            action,
            before: before.installed.clone(),
            target: target.to_owned(),
            boot: self.evidence.boot(),
            started: now()?,
            attempt: format!("{attempt:032x}"),
            stage: Stage::Starting,
            reboot: false,
        });
        // No installer may be launched until the complete record has landed.
        store.save()?;
        Ok(Ticket {
            store: Arc::new(Mutex::new(store)),
            evidence: self.evidence.clone(),
        })
    }

    pub(crate) async fn protect<F: Future<Output = InstallResult>>(
        &self,
        app: &App,
        action: Action,
        before: &Availability,
        run: impl FnOnce(Ticket) -> F,
    ) -> InstallResult {
        let ticket = match self.begin(app, action, before) {
            Ok(ticket) => ticket,
            Err(reason) => return InstallResult::Protected(reason.into()),
        };
        // The catalog can change between preflight and the post-install scan.
        // Apply the same target and upgrade checks here as after a restart.
        let result = run(ticket.clone()).await;
        let outcome = match &result {
            InstallResult::Verified(status, _) | InstallResult::AlreadyCurrent(status)
                if !ticket.reached(status) =>
            {
                crate::installer::unverified(
                    "설치 전 확인한 목표 버전에 도달하지 못했습니다. 설치 버전을 다시 확인하세요."
                        .into(),
                    matches!(result, InstallResult::Verified(_, true)),
                )
            }
            _ => result,
        };
        if ticket.finish(&outcome).is_err() {
            let note = format!("{ERROR} 설치 결과를 다시 확인하세요.");
            return if matches!(
                outcome,
                InstallResult::Reboot(_, _) | InstallResult::Verified(_, true)
            ) {
                InstallResult::Reboot(dahagorae_core::utility::Restart::PendingVerification, note)
            } else {
                InstallResult::Stop(note)
            };
        }
        outcome
    }
}

/// The exclusive lock stays alive in detached waiters. Only its last entry
/// belongs to this ticket. No other process can change the file mid-setup.
#[derive(Clone)]
pub(crate) struct Ticket {
    store: Arc<Mutex<Locked>>,
    evidence: Arc<dyn Evidence + Send + Sync>,
}

impl Ticket {
    fn reached(&self, status: &Availability) -> bool {
        matches!(status.state, State::Current | State::Installed)
            && self.store.lock().is_ok_and(|store| {
                store.entries.last().is_some_and(|entry| {
                    entry.matches(&status.id)
                        && status
                            .installed
                            .as_deref()
                            .is_some_and(|v| entry.reached(v))
                })
            })
    }

    fn change(&self, edit: impl FnOnce(&mut Entry)) -> Result<(), &'static str> {
        let mut store = self.store.lock().map_err(|_| ERROR)?;
        edit(store.entries.last_mut().ok_or(ERROR)?);
        store.save()
    }

    fn record_stage(&self, stage: Stage, reboot: bool) {
        let Ok(mut store) = self.store.lock() else {
            return;
        };
        let Some(entry) = store.entries.last_mut() else {
            return;
        };
        // Only callbacks from the original live ticket share its boot. A new
        // process reviewing the journal must never backfill this timestamp.
        if entry.boot.is_none() {
            entry.boot = self.evidence.boot();
        }
        entry.stage = stage;
        entry.reboot |= reboot;
        store.save_callback();
    }

    pub(crate) fn started(&self, pid: u32) {
        // The pre-launch record is already durable. An inaccessible child
        // stays ambiguous; never infer termination from a failed probe.
        if let Some(Process::Running(created)) = windows::process(pid) {
            self.record_stage(Stage::Running { pid, created }, false);
        }
    }

    pub(crate) fn exited(&self, reboot: bool) {
        self.record_stage(Stage::Exited, reboot);
    }

    pub(crate) fn fallback(&self, target: &str) -> Result<(), &'static str> {
        self.change(|e| {
            e.stage = Stage::Starting;
            e.target = target.to_owned();
        })
    }

    // Only protect() finalizes a result, after checking both success variants.
    fn finish(&self, outcome: &InstallResult) -> Result<(), &'static str> {
        use InstallResult::*;
        match outcome {
            // A process callback may have failed to persist a PID or late
            // exit. Flush the live entry again before reporting the outcome.
            TimedOut(_) | Stop(_) | Unconfirmed(_) => self.store.lock().map_err(|_| ERROR)?.save(),
            Reboot(_, _) | Verified(_, true) => self.change(|e| {
                e.reboot = true;
                e.stage = Stage::Exited;
            }),
            Cancelled
            | Dismissed(_)
            | Denied(_)
            | Failed(_)
            | ManualDownload(_)
            | Verified(_, false)
            | AlreadyCurrent(_)
            | Protected(_) => {
                let mut store = self.store.lock().map_err(|_| ERROR)?;
                store.entries.pop().ok_or(ERROR)?;
                store.save()
            }
        }
    }
}

#[cfg(test)]
#[path = "recovery_tests.rs"]
mod tests;

#[cfg(test)]
pub(crate) fn test_store(path: &std::path::Path) -> Recovery {
    tests::isolated(path)
}

#[cfg(test)]
pub(crate) fn test_ticket(path: &std::path::Path, before: &Availability) -> Ticket {
    tests::isolated(path)
        .begin(
            dahagorae_core::utility::lookup(&before.id).unwrap(),
            Action::Install,
            before,
        )
        .unwrap()
}
