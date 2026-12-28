use base64::{Engine, engine::general_purpose::STANDARD};
use dahagorae_core::{
    catalog::{CATALOG, Catalog, OFFICE_ID},
    drivers::{self, DriverGuide, DriverLink},
    finish::{self, Outcome, Plan},
    hardware::Report,
    settings::{Group, Kind, Preset, Snapshot, Value, find},
    shipping::Card,
    utility::{App, Availability, Mode, Queue},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::{AppHandle, Emitter, State, WebviewWindow};
use win_adapter::{
    admin::{WindowsSettings, elevated},
    backups::{Backups, Choice},
    clipboard, hardware, nvidia,
    recovery::{Recovery, Report as RecoveryReport},
    shortcuts::{Shortcut, open},
    timestamp,
    utilities::{self, UtilityService},
};

type Result<T> = std::result::Result<T, &'static str>;
const LOCKED: &str = "다른 작업이 진행 중입니다. 완료된 후 다시 시도하세요.";
const ERROR: &str = "작업을 완료할 수 없습니다. 다시 시도하세요.";
const STALE: &str = "미리보기가 만료됐습니다. 현재값을 다시 확인하세요.";

pub struct Desktop {
    session: Mutex<Session>,
    catalog: Catalog,
    catalog_warning: Option<&'static str>,
}
impl Default for Desktop {
    fn default() -> Self {
        Self {
            session: Mutex::default(),
            catalog: CATALOG.clone(),
            catalog_warning: None,
        }
    }
}
#[derive(Default)]
struct Session {
    active: Option<Active>,
    inspection: Option<Inspection>,
    driver_lookup: Option<DriverLookup>,
    snapshot: Option<Snapshot>,
    proposal: Option<Proposal>,
    serial: u64,
    result: Option<Outcome>,
    availability: BTreeMap<String, Availability>,
    queue: Option<QueueView>,
    recovery: RecoveryReport,
}

/// Send history only on bootstrap and command completion, never on every
/// progress event. The archived batches are immutable and non-recursive.
#[derive(Clone, Serialize)]
pub struct QueueView {
    #[serde(flatten)]
    current: Queue,
    history: Vec<Queue>,
}

impl Session {
    fn latest_queue(&mut self) -> Option<&QueueView> {
        let view = self.queue.as_mut()?;
        // A detached worker publishes its exit before releasing the lock.
        // Do not advance the revision during an active stream of progress.
        if view.current.done == view.current.jobs.len() && !utilities::installer_running() {
            view.current.collect_late_exits();
        }
        Some(view)
    }

    fn record_queue(&mut self, progress: &Queue) {
        if self.queue.as_ref().is_some_and(|view| {
            (view.current.batch_id, view.current.revision) >= (progress.batch_id, progress.revision)
        }) {
            return;
        }
        // A prior successful job in a retry may now have a fresher scan.
        for item in progress
            .jobs
            .iter()
            .filter(|j| j.attempt == progress.retries + 1)
            .filter_map(|j| j.version.as_ref())
        {
            self.availability.insert(item.id.clone(), item.clone());
        }
        if let Some(view) = &mut self.queue {
            let previous = std::mem::replace(&mut view.current, progress.clone());
            if previous.batch_id != progress.batch_id {
                view.history.push(previous);
            }
        } else {
            self.queue = Some(QueueView {
                current: progress.clone(),
                history: Vec::new(),
            });
        }
    }

    fn record_scan(&mut self, item: &Availability, can_recheck: bool) {
        self.availability.insert(item.id.clone(), item.clone());
        if can_recheck
            && !self.recovery.blocked(&item.id)
            && let Some(view) = &mut self.queue
        {
            view.current.rechecked(item);
        }
    }

    fn record_recovery(&mut self, report: RecoveryReport) {
        if report.error.is_none()
            && let Some(view) = &mut self.queue
        {
            view.current.collect_late_exits();
            for id in view.current.blocked_ids.clone() {
                if !report.blocked(&id) {
                    view.current.release_hold(&id);
                }
            }
        }
        self.recovery = report;
    }

    fn clear_inspection(&mut self) {
        self.inspection = None;
        self.driver_lookup = None;
    }
}

struct Active {
    task: &'static str,
    cancel: Arc<AtomicBool>,
}
struct Proposal {
    ticket: u64,
    plan: Plan,
    point: bool,
}
struct Guard<'a>(&'a Desktop);
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if let Ok(mut data) = self.0.session.lock() {
            data.active = None;
        }
    }
}
impl Desktop {
    pub fn load() -> Self {
        let mut desktop = match win_adapter::catalog::load() {
            Ok(catalog) => Self {
                catalog,
                ..Self::default()
            },
            Err(message) => Self {
                catalog_warning: Some(message),
                ..Self::default()
            },
        };
        let report = Recovery::local().review(&desktop.catalog, &[]);
        if let Ok(data) = desktop.session.get_mut() {
            data.record_recovery(report);
        }
        desktop
    }
    fn lock(&self) -> Result<MutexGuard<'_, Session>> {
        self.session.lock().map_err(|_| ERROR)
    }
    fn begin(&self, task: &'static str) -> Result<Guard<'_>> {
        let mut data = self.lock()?;
        if data.active.is_some() {
            return Err(LOCKED);
        }
        data.active = Some(Active {
            task,
            cancel: Arc::default(),
        });
        data.proposal = None;
        Ok(Guard(self))
    }
    fn cancellation(&self) -> Result<Arc<AtomicBool>> {
        self.lock()?
            .active
            .as_ref()
            .map(|a| a.cancel.clone())
            .ok_or(ERROR)
    }
    pub fn protect_close(&self) -> bool {
        self.lock().is_ok_and(|data| {
            data.active
                .as_ref()
                .is_some_and(|a| matches!(a.task, "queue" | "finish"))
        })
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub report: Report,
    pub drivers: Vec<DriverGuide>,
    pub time: String,
    pub generation: u64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Startup {
    catalog: Vec<App>,
    driver_fallback: DriverGuide,
    catalog_warning: Option<&'static str>,
    inspection: Option<Inspection>,
    availability: Vec<Availability>,
    queue: Option<QueueView>,
    recovery: RecoveryReport,
    result: Option<Outcome>,
    active: Option<&'static str>,
    elevated: bool,
    tools_ready: bool,
}
#[tauri::command]
pub fn bootstrap(state: State<'_, Desktop>) -> Result<Startup> {
    let mut data = state.lock()?;
    Ok(Startup {
        catalog: state.catalog.to_vec(),
        driver_fallback: drivers::guide(None),
        catalog_warning: state.catalog_warning,
        inspection: data.inspection.clone(),
        availability: data.availability.values().cloned().collect(),
        queue: data.latest_queue().cloned(),
        recovery: data.recovery.clone(),
        result: data.result.clone(),
        active: data.active.as_ref().map(|a| a.task),
        elevated: elevated(),
        tools_ready: utilities::tools_ready(),
    })
}

#[tauri::command]
pub async fn detect_pc(app: AppHandle, state: State<'_, Desktop>) -> Result<Inspection> {
    let _guard = state.begin("detect")?;
    state.lock()?.clear_inspection();
    let (report, drivers) = hardware::detect(|done, total, label| {
        let _ = app.emit_to(
            "main",
            "probe-progress",
            serde_json::json!({"done":done,"total":total,"label":label}),
        );
    })
    .await;
    if !report.has_measurements() {
        return Err("사양과 설정을 모두 조회하지 못했습니다. 잠시 후 다시 감지하세요.");
    }
    let mut data = state.lock()?;
    data.serial += 1;
    let result = Inspection {
        drivers,
        report,
        time: timestamp(),
        generation: data.serial,
    };
    data.inspection = Some(result.clone());
    Ok(result)
}

#[derive(Clone, Serialize)]
pub struct DriverLookup {
    generation: u64,
    drivers: Vec<DriverGuide>,
}

#[tauri::command]
pub async fn lookup_drivers(state: State<'_, Desktop>) -> Result<DriverLookup> {
    let _guard = state.begin("drivers")?;
    let detected = {
        let mut data = state.lock()?;
        data.driver_lookup = None;
        data.inspection.as_ref().map(|i| i.drivers.clone())
    };
    let drivers = nvidia::lookup(detected).await;
    let mut data = state.lock()?;
    data.serial += 1;
    let result = DriverLookup {
        generation: data.serial,
        drivers,
    };
    data.driver_lookup = Some(result.clone());
    Ok(result)
}

async fn read_snapshot() -> Result<Snapshot> {
    tauri::async_runtime::spawn_blocking(|| finish::snapshot(&WindowsSettings::default()))
        .await
        .map_err(|_| ERROR)
}
#[tauri::command]
pub async fn settings_view(state: State<'_, Desktop>) -> Result<Vec<Preset>> {
    let _guard = state.begin("read")?;
    let current = read_snapshot().await?;
    let mut data = state.lock()?;
    let result = current.presets();
    data.snapshot = Some(current);
    Ok(result)
}
#[derive(Serialize)]
pub struct PreviewRow {
    name: String,
    path: String,
    kind: Kind,
    before: Value,
    after: Value,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    ticket: u64,
    rows: Vec<PreviewRow>,
    restore: bool,
    point: bool,
}
fn prepare(data: &mut Session, plan: Plan, point: bool) -> Result<Preview> {
    let mut rows = vec![];
    for c in plan.changes() {
        let s = find(&c.id).ok_or(ERROR)?;
        rows.push(PreviewRow {
            name: c.id.clone(),
            path: s.location(),
            kind: s.kind,
            before: c.before.clone(),
            after: c.after.clone(),
        });
    }
    data.serial += 1;
    let ticket = data.serial;
    let preview = Preview {
        ticket,
        rows,
        restore: plan.restoring(),
        point,
    };
    data.proposal = Some(Proposal {
        ticket,
        plan,
        point,
    });
    Ok(preview)
}
#[tauri::command]
pub async fn preview_finish(
    state: State<'_, Desktop>,
    selected: Vec<Group>,
    point: bool,
) -> Result<Preview> {
    let _guard = state.begin("read")?;
    let current = read_snapshot().await?;
    let mut data = state.lock()?;
    let before = data.snapshot.as_ref().ok_or(STALE)?;
    let plan = Plan::apply(&current, &selected)?;
    if plan != Plan::apply(before, &selected)? {
        return Err(STALE);
    }
    prepare(&mut data, plan, point)
}
#[tauri::command]
pub async fn list_backups(state: State<'_, Desktop>) -> Result<Vec<Choice>> {
    let _guard = state.begin("read")?;
    tauri::async_runtime::spawn_blocking(|| Backups::default().list())
        .await
        .map_err(|_| ERROR)
}
#[tauri::command]
pub async fn preview_restore(
    state: State<'_, Desktop>,
    id: String,
    point: bool,
) -> Result<Preview> {
    let _guard = state.begin("read")?;
    let journal = tauri::async_runtime::spawn_blocking(move || Backups::default().load(&id))
        .await
        .map_err(|_| ERROR)??;
    let plan = Plan::restore(&read_snapshot().await?, &journal)?;
    let mut data = state.lock()?;
    prepare(&mut data, plan, point)
}

fn discard(state: &Desktop, ticket: u64) -> Result<()> {
    let mut data = state.lock()?;
    if data.proposal.as_ref().is_some_and(|p| p.ticket == ticket) {
        data.proposal = None;
    }
    Ok(())
}
#[tauri::command]
pub fn discard_preview(state: State<'_, Desktop>, ticket: u64) -> Result<()> {
    discard(&state, ticket)
}

// Only a single-use reference to a backend-generated plan crosses IPC.
// Neither registry paths nor before/after values are accepted from a webview.
fn redeem(state: &Desktop, ticket: u64) -> Result<(Guard<'_>, Proposal)> {
    let mut data = state.lock()?;
    if data.active.is_some() {
        return Err(LOCKED);
    }
    let p = data
        .proposal
        .take()
        .filter(|p| p.ticket == ticket && !p.plan.changes().is_empty())
        .ok_or(STALE)?;
    data.active = Some(Active {
        task: "finish",
        cancel: Arc::default(),
    });
    data.snapshot = None;
    Ok((Guard(state), p))
}
#[tauri::command]
pub async fn commit_finish(
    state: State<'_, Desktop>,
    ticket: u64,
    confirmed: bool,
) -> Result<Outcome> {
    if !confirmed {
        return Err("변경 확인이 필요합니다.");
    }
    let (_guard, proposal) = redeem(&state, ticket)?;
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        finish::execute(
            &mut WindowsSettings::default(),
            &mut Backups::default(),
            &proposal.plan,
            proposal.point,
        )
    })
    .await
    .map_err(|_| ERROR)?;
    state.lock()?.result = Some(outcome.clone());
    Ok(outcome)
}

#[tauri::command]
pub async fn scan_apps(
    app: AppHandle,
    state: State<'_, Desktop>,
    ids: Vec<String>,
) -> Result<Vec<Availability>> {
    let items = state.catalog.select(&ids)?;
    let _guard = state.begin("scan")?;
    let cancel = state.cancellation()?;
    // A timed-out installer may finish while the scan is in progress.
    // Only a scan which starts after its waiter exits can clear a lock.
    let can_recheck = !utilities::installer_running();
    {
        let mut data = state.lock()?;
        for item in &items {
            data.availability.remove(&item.id);
        }
    }
    let found = utilities::scan(
        state.catalog.clone(),
        items,
        true,
        cancel,
        |item, done, total| {
            if let Ok(mut data) = state.lock() {
                data.record_scan(item, can_recheck);
            }
            let _ = app.emit_to(
                "main",
                "scan-progress",
                serde_json::json!({"item":item,"done":done,"total":total}),
            );
        },
    )
    .await;
    let report = Recovery::local().review(&state.catalog, if can_recheck { &found } else { &[] });
    state.lock()?.record_recovery(report);
    Ok(found)
}

#[derive(Serialize)]
pub struct InstallationReview {
    recovery: RecoveryReport,
    queue: Option<QueueView>,
}

#[tauri::command]
pub async fn review_installations(
    state: State<'_, Desktop>,
    release: Option<String>,
    confirmed: bool,
) -> Result<InstallationReview> {
    let _guard = state.begin("read")?;
    let store = Recovery::local();
    let report = if let Some(token) = release {
        if utilities::installer_running() {
            return Err(LOCKED);
        }
        store.release(&state.catalog, &token, confirmed)?
    } else {
        store.review(&state.catalog, &[])
    };
    let mut data = state.lock()?;
    data.record_recovery(report);
    Ok(InstallationReview {
        recovery: data.recovery.clone(),
        queue: data.latest_queue().cloned(),
    })
}

#[derive(Serialize)]
pub struct BatchResult {
    #[serde(flatten)]
    queue: QueueView,
    recovery: RecoveryReport,
}

fn confirmed_queue(
    catalog: &Catalog,
    ids: &[String],
    mode: Mode,
    confirmed: bool,
    office_confirmed: bool,
) -> Result<Queue> {
    if !confirmed {
        return Err("선택한 프로그램과 사용 조건을 확인하세요.");
    }
    if ids.iter().any(|id| id == OFFICE_ID) && !office_confirmed {
        return Err("이음오피스 지정 파일과 코드 서명 안내를 확인하세요.");
    }
    Queue::in_catalog(catalog, ids, mode)
}
#[tauri::command]
pub async fn run_queue(
    app: AppHandle,
    state: State<'_, Desktop>,
    ids: Vec<String>,
    mode: Mode,
    confirmed: bool,
    office_confirmed: Option<bool>,
    retry_batch: Option<u64>,
) -> Result<BatchResult> {
    let confirmed = confirmed_queue(
        &state.catalog,
        &ids,
        mode,
        confirmed,
        office_confirmed.unwrap_or(false),
    )?;
    let _guard = state.begin("queue")?;
    if utilities::installer_running() {
        return Err(
            "이전 설치가 진행 중입니다. 설치 창을 확인하고 종료 후 전체 버전을 다시 조회하세요.",
        );
    }
    // Validate again under the native work guard. The adapter also claims
    // its own durable ticket immediately before each individual launch.
    let store = Recovery::local();
    let report = store.review(&state.catalog, &[]);
    let allowed = report.check(&ids);
    state.lock()?.record_recovery(report);
    allowed?;
    let mut queue = confirmed.following(
        state.lock()?.queue.as_mut().map(|view| &mut view.current),
        retry_batch,
    )?;
    let stop = state.cancellation()?;
    queue
        .run(
            &UtilityService::for_queue(state.catalog.clone(), stop.clone()),
            || stop.load(Ordering::Acquire),
            |progress| {
                if let Ok(mut data) = state.lock() {
                    data.record_queue(progress);
                }
                let _ = app.emit_to("main", "queue-progress", progress);
            },
        )
        .await;
    let report = store.review(&state.catalog, &[]);
    let mut data = state.lock()?;
    data.record_recovery(report);
    Ok(BatchResult {
        queue: data.latest_queue().cloned().ok_or(ERROR)?,
        recovery: data.recovery.clone(),
    })
}
#[tauri::command]
pub fn cancel_work(state: State<'_, Desktop>) -> Result<()> {
    if let Some(a) = state
        .lock()?
        .active
        .as_ref()
        .filter(|a| matches!(a.task, "queue" | "scan"))
    {
        a.cancel.store(true, Ordering::Release);
    }
    Ok(())
}

fn card(state: &Desktop, generation: u64, memo: &str) -> Result<Card> {
    let data = state.lock()?;
    if data.active.as_ref().is_some_and(|a| a.task == "detect") {
        return Err(LOCKED);
    }
    let info = data
        .inspection
        .as_ref()
        .filter(|i| i.generation == generation)
        .ok_or("먼저 내 PC를 감지하세요.")?;
    Card::at(&info.report, memo, &info.time)
}
#[tauri::command]
pub fn shipping_card(state: State<'_, Desktop>, generation: u64, memo: String) -> Result<Card> {
    card(&state, generation, &memo)
}

#[derive(Deserialize)]
#[serde(tag = "format", rename_all = "camelCase", deny_unknown_fields)]
pub enum CopyData {
    Text,
    Png { image: String },
}
#[tauri::command]
pub async fn copy_card(
    window: WebviewWindow,
    state: State<'_, Desktop>,
    generation: u64,
    memo: String,
    payload: CopyData,
) -> Result<()> {
    let _guard = state.begin("copy")?;
    let card = card(&state, generation, &memo)?;
    let handle = window.hwnd().map_err(|_| ERROR)?.0 as isize;
    tauri::async_runtime::spawn_blocking(move || match payload {
        CopyData::Text => clipboard::copy_text(handle, &card.text()),
        CopyData::Png { image } => {
            if image.len() > 16 * 1024 * 1024 {
                return Err("이미지가 너무 큽니다.");
            }
            let png = STANDARD.decode(image).map_err(|_| ERROR)?;
            clipboard::copy_png(handle, &png)
        }
    })
    .await
    .map_err(|_| ERROR)?
}
// Resolve indices against the same generation shown by the webview. No
// caller-supplied destination or GPU string reaches the external browser.
fn driver_link(
    state: &Desktop,
    generation: Option<u64>,
    gpu: usize,
    link: usize,
) -> Result<DriverLink> {
    let data = state.lock()?;
    let invalid = "GPU 정보를 다시 확인하세요.";
    if data
        .active
        .as_ref()
        .is_some_and(|active| matches!(active.task, "detect" | "drivers"))
    {
        return Err(invalid);
    }
    let inspection = data.inspection.as_ref().map(|i| (i.generation, &i.drivers));
    let lookup = data
        .driver_lookup
        .as_ref()
        .map(|i| (i.generation, &i.drivers));
    let current = inspection.into_iter().chain(lookup).max_by_key(|(g, _)| *g);
    let guides = match (current, generation) {
        (Some((latest, guides)), Some(shown)) if latest == shown => guides,
        (None, None) if gpu == 0 => {
            return drivers::guide(None).links.get(link).cloned().ok_or(invalid);
        }
        _ => return Err(invalid),
    };
    guides
        .get(gpu)
        .and_then(|row| row.links.get(link))
        .cloned()
        .ok_or(invalid)
}

#[tauri::command]
pub async fn open_driver(
    state: State<'_, Desktop>,
    generation: Option<u64>,
    gpu: usize,
    link: usize,
) -> Result<()> {
    let target = driver_link(&state, generation, gpu, link)?;
    tauri::async_runtime::spawn_blocking(move || win_adapter::shortcuts::open_driver(&target))
        .await
        .map_err(|_| ERROR)?
}

#[tauri::command]
pub async fn open_tool(target: Shortcut) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || open(target))
        .await
        .map_err(|_| ERROR)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use dahagorae_core::hardware::Inventory;

    #[test]
    fn unsigned_office_requires_separate_consent_before_any_work() {
        let office = ["Git.Git".into(), OFFICE_ID.into()];
        for mode in [Mode::Ensure, Mode::Updates] {
            assert!(confirmed_queue(&CATALOG, &office, mode, false, true).is_err());
            assert!(confirmed_queue(&CATALOG, &office, mode, true, false).is_err());
            assert!(confirmed_queue(&CATALOG, &office, mode, true, true).is_ok());
            assert!(confirmed_queue(&CATALOG, &["Git.Git".into()], mode, true, false).is_ok());
            assert!(
                confirmed_queue(&CATALOG, &["Nvidia.NvidiaApp".into()], mode, true, true).is_err()
            );
        }
    }
    #[test]
    fn queue_views_keep_one_batch_per_run_and_never_roll_back_a_newer_scan() {
        use dahagorae_core::utility::{Phase, State as VersionState};
        let mut session = Session::default();
        let first = "Git.Git";
        let second = "Kakao.KakaoTalk";
        let confirmed =
            |ids: &[String]| confirmed_queue(&CATALOG, ids, Mode::Ensure, true, false).unwrap();
        let mut original = confirmed(&[first.into(), second.into()]);
        original.jobs[0].phase = Phase::Succeeded;
        original.jobs[0].reboot = true;
        original.reboot_required = true;
        let mut scanned = Availability {
            id: first.into(),
            package: Some(first.into()),
            installed: Some("1".into()),
            latest: Some("1".into()),
            state: VersionState::Current,
            note: String::new(),
        };
        original.jobs[0].version = Some(scanned.clone());
        original.jobs[1].phase = Phase::Failed;
        original.done = 2;
        session.record_queue(&original);
        scanned.installed = Some("2".into());
        scanned.latest = Some("2".into());
        session.record_scan(&scanned, true);
        let batch = original.batch_id;
        let mut retry = confirmed(&[second.into()])
            .following(Some(&mut original), Some(batch))
            .unwrap();
        session.record_queue(&retry);
        assert!(session.queue.as_ref().unwrap().history.is_empty());
        assert_eq!(session.availability[first].installed.as_deref(), Some("2"));
        retry.jobs[1].phase = Phase::TimedOut;
        retry.blocked_ids.insert(second.into());
        retry.revision += 1;
        retry.done = 2;
        session.record_queue(&retry);
        let next = confirmed(&[first.into()])
            .following(Some(&mut retry), None)
            .unwrap();
        session.record_queue(&next);
        session.record_queue(&original);
        let view = serde_json::to_value(&session.queue).unwrap();
        assert_eq!(view["batchId"], 2);
        assert_eq!(view["rebootRequired"], true);
        assert_eq!(view["blockedIds"], serde_json::json!([second]));
        assert_eq!(view["history"].as_array().unwrap().len(), 1);
        assert_eq!(view["history"][0]["retries"], 1);
        assert_eq!(view["history"][0]["jobs"][1]["phase"], "timedOut");
        assert!(view["history"][0].get("history").is_none());
        assert!(view["history"][0].get("catalog").is_none());
        assert_eq!(session.availability[first].installed.as_deref(), Some("2"));

        scanned.id = second.into();
        scanned.package = Some(second.into());
        for finished in [false, true] {
            session.record_scan(&scanned, finished);
            let current = &session.queue.as_ref().unwrap().current;
            assert_eq!(current.blocked_ids.contains(second), !finished);
        }
    }
    #[tokio::test]
    async fn reloading_the_queue_collects_late_reboot_once_without_replaying_the_timeout() {
        use dahagorae_core::utility::{
            Action, InstallProgress, InstallResult, InstallerReceipt, State as VersionState,
            UtilityPort,
        };

        struct Slow(InstallerReceipt);
        impl UtilityPort for Slow {
            async fn inspect(&self, app: &App) -> Availability {
                Availability {
                    state: VersionState::Missing,
                    ..Availability::unavailable(app, "모의 미설치")
                }
            }
            async fn install(
                &self,
                _: &App,
                _: Action,
                _: &Availability,
                _: &mut InstallProgress<'_>,
            ) -> InstallResult {
                InstallResult::TimedOut(self.0.clone())
            }
        }
        let mut session = Session::default();
        let port = Slow(InstallerReceipt::default());
        let mut queue =
            confirmed_queue(&CATALOG, &[OFFICE_ID.into()], Mode::Ensure, true, true).unwrap();
        queue
            .run(&port, || false, |status| session.record_queue(status))
            .await;
        assert!(!session.latest_queue().unwrap().current.reboot_required);
        port.0.record(3010, true);
        let snapshot = serde_json::to_value(session.latest_queue()).unwrap();
        assert_eq!(snapshot["rebootRequired"], true);
        assert_eq!(snapshot["blockedIds"], serde_json::json!([OFFICE_ID]));
        assert_eq!(snapshot["jobs"][0]["phase"], "timedOut");
        assert_eq!(snapshot["jobs"][0]["reboot"], true);
        assert_eq!(snapshot["revision"], queue.revision + 1);
        session.record_queue(&queue);
        assert_eq!(
            serde_json::to_value(session.latest_queue()).unwrap(),
            snapshot
        );
    }
    #[test]
    fn driver_targets_are_bound_to_the_visible_generation_and_index() {
        let state = Desktop::default();
        assert_eq!(driver_link(&state, None, 0, 2).unwrap().vendor, "Intel");
        assert!(driver_link(&state, None, 0, 3).is_err());
        assert!(driver_link(&state, None, 1, 0).is_err());
        state.lock().unwrap().driver_lookup = Some(DriverLookup {
            generation: 4,
            drivers: vec![drivers::guide(Some("NVIDIA GeForce RTX 3060"))],
        });
        assert_eq!(driver_link(&state, Some(4), 0, 0).unwrap().vendor, "NVIDIA");
        assert!(driver_link(&state, Some(3), 0, 0).is_err());
        assert!(driver_link(&state, None, 0, 0).is_err());
        assert!(driver_link(&state, Some(4), 0, 1).is_err());
        let guard = state.begin("drivers").unwrap();
        assert!(driver_link(&state, Some(4), 0, 0).is_err());
        drop(guard);
        let guard = state.begin("detect").unwrap();
        assert!(driver_link(&state, None, 0, 0).is_err());
        drop(guard);
        state.lock().unwrap().inspection = Some(Inspection {
            report: Report::build(&Inventory::default()),
            drivers: vec![
                drivers::guide(Some("Intel Arc A770")),
                drivers::guide(Some("RTX 4080")),
            ],
            time: String::new(),
            generation: 5,
        });
        assert!(driver_link(&state, None, 0, 0).is_err());
        assert!(driver_link(&state, Some(4), 0, 0).is_err());
        assert!(driver_link(&state, Some(4), 1, 0).is_err());
        assert!(driver_link(&state, Some(5), 1, 1).is_err());
        assert!(driver_link(&state, Some(5), usize::MAX, 0).is_err());
        assert_eq!(driver_link(&state, Some(5), 1, 0).unwrap().vendor, "NVIDIA");
        state.lock().unwrap().driver_lookup = Some(DriverLookup {
            generation: 6,
            drivers: vec![drivers::guide(Some("AMD Radeon RX 7800 XT"))],
        });
        assert_eq!(driver_link(&state, Some(6), 0, 0).unwrap().vendor, "AMD");
        assert!(driver_link(&state, Some(6), 1, 0).is_err());
        assert!(driver_link(&state, Some(5), 1, 0).is_err());
        assert!(driver_link(&state, Some(4), 0, 0).is_err());
    }
    fn plan() -> Plan {
        let mut snapshot = Snapshot::default();
        snapshot.0.insert("HideFileExt", Value::dword(1));
        Plan::apply(&snapshot, &[Group::Extensions]).unwrap()
    }
    #[test]
    fn tickets_are_single_use_and_activity_is_exclusive() {
        let state = Desktop::default();
        let ticket = prepare(&mut state.lock().unwrap(), plan(), true)
            .unwrap()
            .ticket;
        let (guard, proposal) = redeem(&state, ticket).unwrap();
        assert!(proposal.point && state.protect_close());
        assert!(state.begin("queue").is_err());
        drop(guard);
        assert!(redeem(&state, ticket).is_err());
        let job = state.begin("scan").unwrap();
        assert!(!state.protect_close());
        assert!(!state.cancellation().unwrap().load(Ordering::Acquire));
        drop(job);
    }
    #[test]
    fn intervening_reads_and_incorrect_tickets_invalidate_preview() {
        let state = Desktop::default();
        let first = prepare(&mut state.lock().unwrap(), plan(), false).unwrap();
        assert!(redeem(&state, first.ticket + 1).is_err());
        assert!(redeem(&state, first.ticket).is_err());
        let next = prepare(&mut state.lock().unwrap(), plan(), false).unwrap();
        drop(state.begin("read").unwrap());
        assert!(redeem(&state, next.ticket).is_err());
    }
    #[test]
    fn cancellation_revokes_only_the_visible_plan() {
        let state = Desktop::default();
        let first = prepare(&mut state.lock().unwrap(), plan(), false).unwrap();
        discard(&state, first.ticket).unwrap();
        assert!(redeem(&state, first.ticket).is_err());
        let second = prepare(&mut state.lock().unwrap(), plan(), false).unwrap();
        discard(&state, first.ticket).unwrap();
        assert!(redeem(&state, second.ticket).is_ok());
    }
    #[test]
    fn shipping_generation_cannot_be_replayed_after_rescan() {
        let state = Desktop::default();
        assert!(card(&state, 1, "").is_err());
        state.lock().unwrap().inspection = Some(Inspection {
            report: Report::build(&Inventory::default()),
            drivers: vec![drivers::guide(None)],
            time: "20261221_094512".into(),
            generation: 2,
        });
        assert!(card(&state, 1, "").is_err());
        assert_eq!(
            card(&state, 2, "완료").unwrap().detected_at,
            "2026-12-21 09:45:12"
        );
        assert!(card(&state, 2, "PC 이름 TEST").is_err());
        let guard = state.begin("copy").unwrap();
        assert!(state.begin("detect").is_err());
        drop(guard);
        let _guard = state.begin("detect").unwrap();
        assert!(card(&state, 2, "이전 카드").is_err());
        assert!(state.begin("copy").is_err());
    }
    #[test]
    fn detection_reset_preserves_finish_snapshot_for_preview() {
        let mut session = Session::default();
        let mut snapshot = Snapshot::default();
        snapshot.0.insert("HideFileExt", Value::dword(1));
        session.snapshot = Some(snapshot.clone());
        session.inspection = Some(Inspection {
            report: Report::build(&Inventory::default()),
            drivers: vec![drivers::guide(None)],
            time: String::new(),
            generation: 1,
        });
        session.driver_lookup = Some(DriverLookup {
            generation: 2,
            drivers: vec![drivers::guide(None)],
        });
        session.clear_inspection();
        assert!(session.inspection.is_none());
        assert!(session.driver_lookup.is_none());
        assert_eq!(session.snapshot.as_ref(), Some(&snapshot));
        assert_eq!(
            Plan::apply(session.snapshot.as_ref().unwrap(), &[Group::Extensions])
                .unwrap()
                .changes()
                .len(),
            1
        );
    }
}
