use crate::{
    office,
    portable::{self, Prepared},
    recovery::Recovery,
    winget::Winget,
};
use dahagorae_core::{
    catalog::WHALE_ID,
    utility::{
        Action, App, Availability, Catalog, INSTALL_TIMEOUT_MINUTES, InstallProgress,
        InstallResult, InstallerReceipt, Source, State, UtilityPort,
    },
};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::OnceCell,
    task::{JoinError, JoinSet},
    time::timeout,
};

// Shared by WinGet, signed Bandisoft fallback and the interactive office installer. A timeout leaves the
// guard with the process waiter, so another queue cannot overlap the installer.
static INSTALLING: AtomicBool = AtomicBool::new(false);
// Tests that acquire the real process-wide slot must not race each other.
#[cfg(test)]
pub(crate) static INSTALLER_TEST: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
pub fn installer_running() -> bool {
    INSTALLING.load(Ordering::Acquire)
}

pub(crate) enum WaitError {
    TimedOut(InstallerReceipt),
    Interrupted,
}

impl From<WaitError> for InstallResult {
    fn from(error: WaitError) -> Self {
        match error {
            WaitError::TimedOut(receipt) => Self::TimedOut(receipt),
            WaitError::Interrupted => Self::Stop(
                "설치 프로그램 종료를 확인하지 못했습니다. 설치 창과 완료 여부를 확인하세요."
                    .into(),
            ),
        }
    }
}

pub(crate) struct InstallerGuard;
impl InstallerGuard {
    pub(crate) fn acquire() -> Option<Self> {
        INSTALLING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self)
    }

    pub(crate) async fn wait<T>(
        worker: impl Future<Output = Result<T, JoinError>>,
        cancel: &AtomicBool,
        receipt: InstallerReceipt,
    ) -> Result<T, WaitError> {
        let limit = Duration::from_secs(INSTALL_TIMEOUT_MINUTES * 60);
        Self::wait_for(worker, cancel, receipt, limit).await
    }

    async fn wait_for<T>(
        worker: impl Future<Output = Result<T, JoinError>>,
        cancel: &AtomicBool,
        receipt: InstallerReceipt,
        limit: Duration,
    ) -> Result<T, WaitError> {
        match timeout(limit, worker).await {
            Ok(Ok(result)) => Ok(result),
            Ok(Err(_)) => Err(WaitError::Interrupted),
            Err(_) => {
                // Signal pending verification to skip launch. Dropping the join
                // handle detaches a running waiter, leaving its guard and files
                // alive until the external setup closes by itself.
                cancel.store(true, Ordering::Release);
                Err(WaitError::TimedOut(receipt))
            }
        }
    }
}
impl Drop for InstallerGuard {
    fn drop(&mut self) {
        INSTALLING.store(false, Ordering::Release);
    }
}

pub fn tools_ready() -> bool {
    portable::directory().is_ok_and(|path| path.is_dir())
}

/// One source refresh per explicit batch. No work runs on application startup.
pub struct UtilityService {
    catalog: Catalog,
    cancel: Arc<AtomicBool>,
    winget: OnceCell<Result<Winget, String>>,
    network: OnceCell<Result<reqwest::Client, String>>,
    pending: Mutex<HashMap<String, Prepared>>,
    refresh: bool,
    retain: bool,
}
impl UtilityService {
    fn new(catalog: Catalog, cancel: Arc<AtomicBool>, refresh: bool, retain: bool) -> Self {
        Self {
            catalog,
            cancel,
            winget: OnceCell::new(),
            network: OnceCell::new(),
            pending: Mutex::default(),
            refresh,
            retain,
        }
    }
    pub fn for_queue(catalog: Catalog, cancel: Arc<AtomicBool>) -> Self {
        Self::new(catalog, cancel, true, true)
    }
    async fn cli(&self) -> Result<&Winget, String> {
        self.winget
            .get_or_init(|| Winget::connect(self.refresh))
            .await
            .as_ref()
            .map_err(Clone::clone)
    }
    async fn check(&self, app: &App) -> Result<Availability, String> {
        match app.source {
            Source::Winget => self.cli().await?.inspect(app).await,
            Source::IeumOffice => Ok(office::inspect().await),
            Source::Direct => {
                let client = self
                    .network
                    .get_or_init(|| async { portable::client() })
                    .await
                    .as_ref()
                    .map_err(Clone::clone)?;
                let (status, file) = portable::prepare(client, app).await?;
                if self.retain && matches!(status.state, State::Missing | State::Update) {
                    self.pending
                        .lock()
                        .map_err(|_| "임시 파일 대기열 오류")?
                        .insert(app.id.clone(), file);
                }
                Ok(status)
            }
        }
    }
}
impl UtilityPort for UtilityService {
    async fn inspect(&self, app: &App) -> Availability {
        // Resolve the item again before I/O; implementation never trusts caller-provided metadata.
        let Some(app) = self.catalog.lookup(&app.id) else {
            return Availability::unavailable(app, "목록에 없는 유틸리티입니다.");
        };
        let status = self
            .check(app)
            .await
            .unwrap_or_else(|msg| Availability::unavailable(app, msg));
        if app.id == WHALE_ID && matches!(status.state, State::Unknown | State::Unavailable) {
            return crate::winget::whale_fallback(app, status).await;
        }
        status
    }
    async fn install(
        &self,
        app: &App,
        action: Action,
        before: &Availability,
        progress: &mut InstallProgress<'_>,
    ) -> InstallResult {
        use InstallResult::Failed;
        if !self.retain
            || before.id != app.id
            || !matches!(
                (action, before.state),
                (Action::Install, State::Missing) | (Action::Upgrade, State::Update)
            )
        {
            return Failed("설치 요청과 확인된 상태가 일치하지 않습니다.".into());
        }
        let Some(app) = self.catalog.lookup(&app.id) else {
            return Failed("목록에 없는 유틸리티입니다.".into());
        };
        if self.cancel.load(Ordering::Acquire) {
            return InstallResult::Cancelled;
        }
        Recovery::local()
            .protect(app, action, before, |ticket| async move {
                if self.cancel.load(Ordering::Acquire) {
                    return InstallResult::Cancelled;
                }
                match app.source {
                    Source::Winget => match self.cli().await {
                        Ok(cli) => {
                            cli.install(app, action, before, self.cancel.clone(), progress, ticket)
                                .await
                        }
                        Err(e) => Failed(e),
                    },
                    Source::IeumOffice => {
                        office::install(before, self.cancel.clone(), ticket).await
                    }
                    Source::Direct => {
                        let item = self
                            .pending
                            .lock()
                            .ok()
                            .and_then(|mut items| items.remove(&app.id));
                        let Some(item) = item else {
                            return Failed("검증된 임시 파일이 없습니다.".into());
                        };
                        let cancel = self.cancel.clone();
                        tokio::task::spawn_blocking(move || {
                            let _ticket = ticket;
                            if cancel.load(Ordering::Acquire) {
                                return InstallResult::Cancelled;
                            }
                            match item.install() {
                                Ok(status) => InstallResult::Verified(status, false),
                                Err(msg) => Failed(msg),
                            }
                        })
                        .await
                        .unwrap_or_else(|_| {
                            InstallResult::Stop("포터블 설치 상태를 확인할 수 없습니다.".into())
                        })
                    }
                }
            })
            .await
    }
}

pub async fn scan(
    catalog: Catalog,
    items: Vec<App>,
    refresh: bool,
    cancel: Arc<AtomicBool>,
    mut emit: impl FnMut(&Availability, usize, usize),
) -> Vec<Availability> {
    let service = Arc::new(UtilityService::new(catalog, cancel.clone(), refresh, false));
    let total = items.len();
    let mut pending = items.into_iter();
    let mut active = JoinSet::new();
    let mut result = Vec::with_capacity(total);
    loop {
        while active.len() < 3 && !cancel.load(Ordering::Acquire) {
            let Some(app) = pending.next() else {
                break;
            };
            let session = service.clone();
            active.spawn(async move { session.inspect(&app).await });
        }
        let Some(read) = active.join_next().await else {
            break;
        };
        if let Ok(a) = read {
            emit(&a, result.len() + 1, total);
            result.push(a);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use dahagorae_core::catalog::CATALOG;

    #[tokio::test]
    #[ignore = "read-only Whale inspection via WinGet and Windows registration, no refresh"]
    async fn live_whale_read_only() {
        let service = UtilityService::new(CATALOG.clone(), Default::default(), false, false);
        let whale = CATALOG.lookup(WHALE_ID).unwrap();
        let status = service.inspect(whale).await;
        let local = crate::winget::whale_fallback(
            whale,
            Availability::unavailable(whale, "모의 조회 실패"),
        )
        .await;
        println!("WinGet {status:?}\nWindows registration {local:?}");
        assert!(status.latest.is_some());
        assert!(local.package.is_none());
        if status.installed.is_some() {
            assert_eq!(status.installed, local.installed);
        }
    }

    #[tokio::test]
    #[ignore = "queries only OBS via WinGet and the local IeumOffice registration, without source refresh"]
    async fn live_obs_and_office_read_only() {
        let apps = CATALOG
            .select(&["OBSProject.OBSStudio".into(), "ieumoffice".into()])
            .unwrap();
        let found = scan(
            CATALOG.clone(),
            apps,
            false,
            Default::default(),
            |item, _, _| {
                println!("{item:?}");
            },
        )
        .await;
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|v| v.state != State::Unavailable));
        let office = found.iter().find(|v| v.id == "ieumoffice").unwrap();
        assert!(office.latest.is_none());
        assert_eq!(
            office.installed.is_some(),
            matches!(office.state, State::Installed | State::Update)
        );
    }

    #[tokio::test]
    async fn installer_slot_is_exclusive_until_the_waiter_releases_it() {
        let _serial = INSTALLER_TEST.lock().await;
        for (code, reboot) in [
            (3010, true),
            (0x8a150109, true),
            (0x8a15010a, true),
            (1641, true),
            (0x8a15010b, true),
            (1603, false),
            (0, false),
        ] {
            let active = InstallerGuard::acquire().unwrap();
            assert!(installer_running());
            assert!(InstallerGuard::acquire().is_none());
            let (finish, wait) = tokio::sync::oneshot::channel();
            let (released, done) = tokio::sync::oneshot::channel();
            let cancel = Arc::new(AtomicBool::new(false));
            let stopped = cancel.clone();
            let receipt = InstallerReceipt::default();
            let exit = receipt.clone();
            let waiter = tokio::spawn(async move {
                // The channel prevents completion until the deadline has
                // already elapsed. No dependence on scheduling or sleeps.
                crate::installer::record_exit(&exit, wait.await.unwrap());
                assert!(installer_running());
                assert_eq!(exit.outcome(), Some((code, reboot)));
                drop(active);
                released.send(stopped.load(Ordering::Acquire)).unwrap();
            });
            let error = InstallerGuard::wait_for(waiter, &cancel, receipt, Duration::ZERO)
                .await
                .unwrap_err();
            let InstallResult::TimedOut(pending) = InstallResult::from(error) else {
                panic!("expected a detached installer");
            };
            assert_eq!(pending.outcome(), None);
            assert!(installer_running());
            assert!(InstallerGuard::acquire().is_none());
            finish.send(code).unwrap();
            assert!(done.await.unwrap());
            assert!(!installer_running());
            assert_eq!(pending.outcome(), Some((code, reboot)));
            assert!(InstallerGuard::acquire().is_some());
        }
    }

    #[tokio::test]
    async fn cancelled_queue_stops_before_dispatch_to_any_source() {
        let service = UtilityService::for_queue(CATALOG.clone(), Arc::new(AtomicBool::new(true)));
        for id in ["Git.Git", "procexp", "ieumoffice"] {
            let app = CATALOG.lookup(id).unwrap();
            let before = Availability {
                state: State::Missing,
                ..Availability::unavailable(app, "")
            };
            assert!(matches!(
                service
                    .install(app, Action::Install, &before, &mut |_| {})
                    .await,
                InstallResult::Cancelled
            ));
        }
        assert!(!service.winget.initialized());
        assert!(!service.network.initialized());
    }
}
