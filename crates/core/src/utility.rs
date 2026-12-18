//! The IPC boundary accepts catalog IDs, never commands, arguments or URLs.
pub use crate::catalog::{App, CATALOG, Catalog, Section, Source, lookup};
use serde::{Deserialize, Serialize};
use std::future::Future;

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

#[derive(Debug, Copy, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Install,
    Upgrade,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Run(Action),
    Skip(String),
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
    Failed,
    Cancelled,
    Unconfirmed,
}
impl Phase {
    pub fn finished(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Skipped | Self::Failed | Self::Cancelled | Self::Unconfirmed
        )
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub phase: Phase,
    pub message: String,
    pub version: Option<Availability>,
    pub reboot: bool,
    pub manual_download: bool,
}
impl Job {
    fn new(app: &App) -> Self {
        Self {
            id: app.id.clone(),
            phase: Phase::Queued,
            message: "대기 중".into(),
            version: None,
            reboot: false,
            manual_download: false,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: String,
    pub phase: Phase,
    pub message: String,
    pub manual_download: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    #[serde(skip)]
    catalog: Catalog,
    pub jobs: Vec<Job>,
    pub log: Vec<LogEntry>,
    pub mode: Mode,
    pub done: usize,
    pub stopping: bool,
}

#[derive(Debug, Clone)]
pub enum InstallResult {
    Cancelled,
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
            jobs,
            log: Vec::new(),
            mode,
            done: 0,
            stopping: false,
        })
    }
    pub fn retry_ids(&self) -> Vec<String> {
        self.jobs
            .iter()
            .filter(|j| j.phase == Phase::Failed)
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
        self.log.push(LogEntry {
            id: self.jobs[i].id.clone(),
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
        emit(self);
        for i in 0..self.jobs.len() {
            if self.jobs[i].phase != Queued {
                continue;
            }
            self.stopping |= stop();
            if self.stopping {
                self.update(i, Cancelled, "시작 전 취소", &mut emit);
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
                    self.update(i, Failed, message, &mut emit);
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
            self.stopping |= matches!(result, InstallResult::Stop(_));
            match result {
                InstallResult::Cancelled => {
                    self.stopping = true;
                    self.update(i, Cancelled, "설치 시작 전 취소", &mut emit);
                }
                InstallResult::Verified(now, reboot) => {
                    self.jobs[i].version = Some(now);
                    self.jobs[i].reboot = reboot;
                    self.update(
                        i,
                        Succeeded,
                        if reboot {
                            "완료 · 재부팅 필요"
                        } else {
                            "설치 버전 확인 완료"
                        },
                        &mut emit,
                    );
                }
                InstallResult::AlreadyCurrent(now) => {
                    self.jobs[i].version = Some(now);
                    self.update(i, Skipped, "이미 설치된 버전을 유지합니다.", &mut emit);
                }
                InstallResult::Failed(message) => self.update(i, Failed, message, &mut emit),
                InstallResult::ManualDownload(message) => {
                    self.jobs[i].manual_download = true;
                    self.update(i, Failed, message, &mut emit);
                }
                InstallResult::Stop(message) | InstallResult::Unconfirmed(message) => {
                    // A possibly successful installer invalidates the old status.
                    // Require a new check before offering the app as an update again.
                    self.jobs[i].version = Some(Availability {
                        id: app.id.clone(),
                        package: version.package,
                        state: State::Unknown,
                        installed: None,
                        latest: version.latest,
                        note: message.clone(),
                    });
                    self.update(i, Unconfirmed, message, &mut emit);
                }
            }
        }
    }
}
