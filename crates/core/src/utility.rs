//! The IPC boundary accepts catalog IDs, never commands, arguments or URLs.
pub use crate::catalog::{App, CATALOG, Catalog, Section, Source, lookup};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    future::Future,
    sync::{Arc, OnceLock},
};

pub const INSTALL_TIMEOUT_MINUTES: u64 = 30;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Ensure,
    Updates,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Missing,
    Current,
    Installed,
    /// An exact Windows registration vetoes installation. WinGet could
    /// not associate the package, so even a known version is not "current".
    Unlinked,
    Update,
    Unknown,
    Unavailable,
}

#[derive(Debug, Clone, Serialize)]
pub struct Availability {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    pub state: State,
    pub installed: Option<String>,
    pub latest: Option<String>,
    pub note: String,
}
impl Availability {
    pub fn unavailable(app: &App, note: impl Into<String>) -> Self {
        Self {
            id: app.id.clone(),
            package: None,
            state: State::Unavailable,
            installed: None,
            latest: None,
            note: note.into(),
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Install,
    Upgrade,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Run(Action),
    Skip(String),
    UpdateCheck(String),
    Fail(String),
}
pub fn decide(mode: Mode, availability: &Availability) -> Decision {
    use State::*;
    match availability.state {
        Missing if mode == Mode::Updates => {
            Decision::Skip("설치되지 않아 업데이트에서 제외했습니다.".into())
        }
        Missing => Decision::Run(Action::Install),
        Update => Decision::Run(Action::Upgrade),
        Current => Decision::Skip("이미 최신 상태입니다.".into()),
        Installed => Decision::Skip(availability.note.clone()),
        Unlinked => Decision::UpdateCheck(availability.note.clone()),
        Unknown | Unavailable => Decision::Fail(availability.note.clone()),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Queued,
    Checking,
    Installing,
    Updating,
    Succeeded,
    Skipped,
    UpdateCheck,
    NeedsCheck,
    LookupError,
    Failed,
    Cancelled,
    Denied,
    TimedOut,
    Stopped,
    Unconfirmed,
}
impl Phase {
    pub fn finished(self) -> bool {
        !matches!(
            self,
            Self::Queued | Self::Checking | Self::Installing | Self::Updating
        )
    }
    fn retryable(self) -> bool {
        matches!(self, Self::Failed | Self::Denied | Self::LookupError)
    }
}
/// One installer invocation, shared only by its waiter and timed-out job.
/// The process may still finish after the UI deadline. An exit code alone
/// never verifies installation; only a new version check can lift the block.
#[derive(Debug, Default, Clone)]
pub struct InstallerReceipt(Arc<OnceLock<(u32, bool)>>);

impl InstallerReceipt {
    pub fn record(&self, code: u32, reboot: bool) {
        let _ = self.0.set((code, reboot));
    }
    pub fn outcome(&self) -> Option<(u32, bool)> {
        self.0.get().copied()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub attempt: usize,
    pub phase: Phase,
    pub message: String,
    pub version: Option<Availability>,
    pub reboot: bool,
    pub manual_download: bool,
    #[serde(skip)]
    receipt: Option<InstallerReceipt>,
}
impl Job {
    fn new(app: &App) -> Self {
        Self {
            id: app.id.clone(),
            attempt: 1,
            phase: Phase::Queued,
            message: "대기 중".into(),
            version: None,
            reboot: false,
            manual_download: false,
            receipt: None,
        }
    }
    fn retryable(&self) -> bool {
        self.phase.retryable() && !self.reboot
    }
    fn finish(&mut self, result: InstallResult, before: Availability) -> (Phase, String) {
        use Phase::*;
        let (phase, message) = match result {
            InstallResult::Cancelled => (Cancelled, "설치 시작 전 취소".into()),
            InstallResult::Dismissed(message) => (Cancelled, message),
            InstallResult::Denied(message) => (Denied, message),
            InstallResult::TimedOut(receipt) => {
                self.receipt = Some(receipt);
                (
                    TimedOut,
                    format!(
                        "{INSTALL_TIMEOUT_MINUTES}분이 경과했습니다. 설치 창과 설치 완료 여부를 확인한 뒤 전체 버전을 다시 조회하세요. 설치 프로그램을 강제 종료하지 않았습니다."
                    ),
                )
            }
            InstallResult::Verified(now, reboot) => {
                self.version = Some(now);
                self.reboot = reboot;
                (
                    Succeeded,
                    if reboot {
                        "완료 · 재부팅 필요"
                    } else {
                        "설치 버전 확인 완료"
                    }
                    .into(),
                )
            }
            InstallResult::AlreadyCurrent(now) => {
                self.version = Some(now);
                (Skipped, "이미 설치된 버전을 유지합니다.".into())
            }
            InstallResult::Protected(message) => (Stopped, message),
            InstallResult::Failed(message) => (Failed, message),
            InstallResult::ManualDownload(message) => {
                self.manual_download = true;
                (Failed, message)
            }
            InstallResult::Stop(message) | InstallResult::Unconfirmed(message) => {
                (Unconfirmed, message)
            }
            InstallResult::Reboot(kind, message) => {
                self.reboot = true;
                (
                    if kind == Restart::BeforeInstall {
                        Failed
                    } else {
                        Unconfirmed
                    },
                    message,
                )
            }
        };
        if matches!(phase, Unconfirmed | TimedOut) {
            // A possibly successful installer invalidates the old status.
            self.version = Some(Availability {
                state: State::Unknown,
                installed: None,
                note: message.clone(),
                ..before
            });
        }
        (phase, message)
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: String,
    pub attempt: usize,
    pub phase: Phase,
    pub message: String,
    pub manual_download: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    #[serde(skip)]
    catalog: Catalog,
    pub batch_id: u64,
    pub revision: u64,
    pub retries: usize,
    pub jobs: Vec<Job>,
    pub log: Vec<LogEntry>,
    pub mode: Mode,
    pub done: usize,
    pub stopping: bool,
    // Session-wide flags survive starting a separate batch.
    pub reboot_required: bool,
    pub blocked_ids: BTreeSet<String>,
    #[serde(skip)]
    pending_reboot: BTreeSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restart {
    BeforeInstall,
    PendingVerification,
    Initiated,
}

#[derive(Debug, Clone)]
pub enum InstallResult {
    /// No installer was started because its durable guard could not be acquired.
    Protected(String),
    /// The user stopped this queue before launch.
    Cancelled,
    /// An individual installer was dismissed. Other approved jobs may run.
    Dismissed(String),
    Denied(String),
    TimedOut(InstallerReceipt),
    Reboot(Restart, String),
    Verified(Availability, bool),
    AlreadyCurrent(Availability),
    Failed(String),
    /// The fixed vendor download could not be acquired or authenticated.
    ManualDownload(String),
    Unconfirmed(String),
    Stop(String),
}

pub type InstallProgress<'a> = dyn FnMut(String) + Send + 'a;

pub trait UtilityPort: Sync {
    fn inspect(&self, app: &App) -> impl Future<Output = Availability> + Send;
    fn install(
        &self,
        app: &App,
        action: Action,
        before: &Availability,
        progress: &mut InstallProgress<'_>,
    ) -> impl Future<Output = InstallResult> + Send;
}

impl Queue {
    pub fn new(ids: &[String], mode: Mode) -> Result<Self, &'static str> {
        Self::in_catalog(&CATALOG, ids, mode)
    }
    pub fn in_catalog(catalog: &Catalog, ids: &[String], mode: Mode) -> Result<Self, &'static str> {
        let jobs = catalog.select(ids)?.iter().map(Job::new).collect();
        Ok(Self {
            catalog: catalog.clone(),
            batch_id: 1,
            revision: 0,
            retries: 0,
            jobs,
            log: Vec::new(),
            mode,
            done: 0,
            stopping: false,
            reboot_required: false,
            blocked_ids: BTreeSet::new(),
            pending_reboot: BTreeSet::new(),
        })
    }

    /// A retry can only reopen the exact confirmed set from the latest batch.
    /// Its other jobs and the log are retained, but only queued jobs run again.
    pub fn following(
        mut self,
        previous: Option<&mut Self>,
        retry_batch: Option<u64>,
    ) -> Result<Self, &'static str> {
        const STALE: &str = "재시도 대상이 바뀌었습니다. 최근 작업 결과를 다시 확인하세요.";
        let Some(previous) = previous else {
            return if retry_batch.is_none() {
                Ok(self)
            } else {
                Err(STALE)
            };
        };
        if previous.done != previous.jobs.len() {
            return Err("진행 중인 작업이 있습니다.");
        }
        previous.collect_late_exits();
        if let Some(blocked) = self
            .jobs
            .iter()
            .find(|j| previous.blocked_ids.contains(&j.id))
        {
            if previous.pending_reboot.contains(&blocked.id) {
                return Err(
                    "재부팅이 필요한 설치가 있습니다. Windows를 다시 시작한 뒤 설치 버전을 확인하세요.",
                );
            }
            return Err("설치 창을 확인하고 ‘전체 버전 확인’에서 설치 상태를 다시 조회하세요.");
        }
        if let Some(batch_id) = retry_batch {
            if previous.batch_id != batch_id
                || previous.mode != self.mode
                || self.jobs.iter().map(|j| &j.id).ne(previous
                    .jobs
                    .iter()
                    .filter(|j| j.retryable())
                    .map(|j| &j.id))
            {
                return Err(STALE);
            }
            let mut retry = previous.clone();
            retry.retries += 1;
            retry.revision += 1;
            retry.stopping = false;
            for job in retry.jobs.iter_mut().filter(|j| j.retryable()) {
                job.attempt += 1;
                job.phase = Phase::Queued;
                job.message = "재시도 대기 중".into();
                job.version = None;
                job.reboot = false;
                job.manual_download = false;
                retry.done -= 1;
            }
            return Ok(retry);
        }
        self.batch_id = previous.batch_id + 1;
        self.reboot_required = previous.reboot_required;
        self.blocked_ids.clone_from(&previous.blocked_ids);
        self.pending_reboot.clone_from(&previous.pending_reboot);
        Ok(self)
    }

    /// Preserve the deadline and its original log entry. A late exit updates
    /// the action and reboot status without manufacturing a successful job.
    pub fn collect_late_exits(&mut self) {
        for job in &mut self.jobs {
            let Some((code, reboot)) = job.receipt.as_ref().and_then(InstallerReceipt::outcome)
            else {
                continue;
            };
            job.receipt = None;
            job.reboot = reboot;
            let hint = if reboot {
                self.reboot_required = true;
                self.pending_reboot.insert(job.id.clone());
                "시간 초과 후 재부팅 요청을 확인했습니다. Windows를 다시 시작한 뒤 설치 버전을 확인하세요."
            } else {
                "시간 초과 후 설치 프로그램이 종료됐습니다. 전체 버전 확인에서 설치 여부를 다시 조회하세요."
            };
            job.message = hint.into();
            if let Some(version) = &mut job.version {
                version.note = hint.into();
            }
            if let Some(entry) = self
                .log
                .iter_mut()
                .rev()
                .find(|entry| entry.id == job.id && entry.attempt == job.attempt)
            {
                entry
                    .message
                    .push_str(&format!("\n{hint}\n종료 코드 {code} (0x{code:08X})"));
            }
            self.revision += 1;
        }
    }

    /// Only explicit, conclusive scans started after the installer finished
    /// can lift a lock. They do not rewrite the historical job outcome.
    pub fn rechecked(&mut self, status: &Availability) {
        self.collect_late_exits();
        // Windows may still report a missing/old version until it restarts.
        // Never reinstall a pending setup just because the old state remains.
        let resolved = match status.state {
            State::Unknown | State::Unavailable | State::Unlinked => false,
            State::Missing | State::Update => false,
            State::Current | State::Installed => status.installed.is_some(),
        };
        if resolved {
            self.release_hold(&status.id);
        }
    }

    /// A verified recovery or a separately confirmed manual release leaves
    /// history (including any restart advice) untouched.
    pub fn release_hold(&mut self, id: &str) {
        if self.blocked_ids.remove(id) {
            self.pending_reboot.remove(id);
            self.revision += 1;
        }
    }

    pub fn retry_ids(&self) -> Vec<String> {
        self.jobs
            .iter()
            .filter(|j| j.retryable())
            .map(|j| j.id.to_string())
            .collect()
    }
    fn update(
        &mut self,
        i: usize,
        phase: Phase,
        message: impl Into<String>,
        emit: &mut impl FnMut(&Self),
    ) {
        self.jobs[i].phase = phase;
        self.jobs[i].message = message.into();
        self.revision += 1;
        self.reboot_required |= self.jobs[i].reboot;
        if matches!(phase, Phase::Unconfirmed | Phase::TimedOut)
            || (self.jobs[i].reboot && phase != Phase::Succeeded)
        {
            self.blocked_ids.insert(self.jobs[i].id.clone());
            if self.jobs[i].reboot {
                self.pending_reboot.insert(self.jobs[i].id.clone());
            }
        }
        self.log.push(LogEntry {
            id: self.jobs[i].id.clone(),
            attempt: self.jobs[i].attempt,
            phase,
            message: self.jobs[i].message.clone(),
            manual_download: self.jobs[i].manual_download,
        });
        self.done = self.jobs.iter().filter(|j| j.phase.finished()).count();
        emit(self);
    }
    /// Serial execution: no competing MSI transactions. Cancellation never kills
    /// an installer half-way through its own system transaction.
    pub async fn run(
        &mut self,
        port: &impl UtilityPort,
        stop: impl Fn() -> bool,
        mut emit: impl FnMut(&Self) + Send,
    ) {
        use Phase::*;
        let mut interrupted = false;
        emit(self);
        for i in 0..self.jobs.len() {
            if self.jobs[i].phase != Queued {
                continue;
            }
            self.stopping |= stop();
            if self.stopping {
                if interrupted {
                    self.update(
                        i,
                        Stopped,
                        "앞선 설치 상태를 확인해야 하므로 실행하지 않았습니다.",
                        &mut emit,
                    );
                } else {
                    self.update(i, Cancelled, "시작 전 취소", &mut emit);
                }
                continue;
            }
            let app = self
                .catalog
                .lookup(&self.jobs[i].id)
                .expect("validated catalog")
                .clone();
            self.update(
                i,
                Checking,
                if app.source == Source::IeumOffice {
                    "이음오피스 설치 버전 확인 중"
                } else {
                    "설치 여부와 최신 버전 확인 중"
                },
                &mut emit,
            );
            let version = port.inspect(&app).await;
            self.jobs[i].version = Some(version.clone());
            self.stopping |= stop();
            if self.stopping {
                self.update(i, Cancelled, "실행 전 취소", &mut emit);
                continue;
            }
            let action = match decide(self.mode, &version) {
                Decision::Fail(message) if app.source == Source::IeumOffice => {
                    self.update(i, Unconfirmed, message, &mut emit);
                    continue;
                }
                Decision::Fail(message) => {
                    let phase = if version.state == State::Unavailable {
                        LookupError
                    } else {
                        NeedsCheck
                    };
                    self.update(i, phase, message, &mut emit);
                    continue;
                }
                Decision::UpdateCheck(message) => {
                    self.update(i, UpdateCheck, message, &mut emit);
                    continue;
                }
                Decision::Skip(message) => {
                    self.update(i, Skipped, message, &mut emit);
                    continue;
                }
                Decision::Run(action) => action,
            };
            if app.source == Source::IeumOffice {
                self.update(
                    i,
                    if action == Action::Install {
                        Installing
                    } else {
                        Updating
                    },
                    "지정 파일 다운로드·검증 후 설치 창에서 진행해 주세요.",
                    &mut emit,
                );
            } else {
                match action {
                    Action::Install => self.update(i, Installing, "설치 중", &mut emit),
                    Action::Upgrade => self.update(i, Updating, "업데이트 중", &mut emit),
                }
            }
            // Progress never finishes an item or advances the serial queue.
            let phase = self.jobs[i].phase;
            let result = port
                .install(&app, action, &version, &mut |message| {
                    self.update(i, phase, message, &mut emit);
                })
                .await;
            interrupted = matches!(
                result,
                InstallResult::Protected(_)
                    | InstallResult::Stop(_)
                    | InstallResult::TimedOut(_)
                    | InstallResult::Reboot(Restart::Initiated, _)
            );
            self.stopping |= interrupted || matches!(result, InstallResult::Cancelled);
            let (phase, message) = self.jobs[i].finish(result, version);
            self.update(i, phase, message, &mut emit);
        }
    }
}
