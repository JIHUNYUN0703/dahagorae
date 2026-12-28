use super::*;
use dahagorae_core::utility::*;
use std::{
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

const BOOT: &str = "20261220000000";
#[derive(Default)]
struct Fake {
    version: Option<String>,
    running: bool,
    restarted: bool,
}

impl Evidence for Fake {
    fn boot(&self) -> Option<String> {
        Some(BOOT.into())
    }
    fn restarted(&self, entry: &Entry) -> Option<bool> {
        entry.boot.as_ref().map(|_| self.restarted)
    }
    fn process(&self, _: u32) -> Option<Process> {
        Some(if self.running {
            Process::Running(1000)
        } else {
            Process::Exited
        })
    }
    fn installed(&self, _: &App) -> Option<String> {
        self.version.clone()
    }
}

pub(super) fn isolated(path: &Path) -> Recovery {
    Recovery {
        directory: Some(path.to_path_buf()),
        evidence: Arc::new(Fake::default()),
    }
}

const ZIP: &str = "Bandisoft.Bandizip";

// A second copy of this test executable owns the file lock. It deliberately
// exits without a finish callback. No installer or live Windows profile is used.
#[test]
fn recovery_after_worker_process_exits_without_finalizing() {
    const CHILD: &str = "DAHAGORAE_HF4_MOCK_WORKER";
    if let Some(path) = std::env::var_os(CHILD) {
        let dir = PathBuf::from(path);
        assert!(dir.starts_with(std::env::temp_dir()));
        assert!(dir.join("mock-only").is_file());
        let ticket = stage(&dir, ZIP, Action::Upgrade);
        std::mem::forget(ticket);
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(dir.join("mock-only"), b"").unwrap();
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "recovery::tests::recovery_after_worker_process_exits_without_finalizing",
        ])
        .env(CHILD, dir)
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
    assert_eq!(read(dir)["entries"][0]["before"], "8.02");
    let reopened = isolated(dir);
    let report = reopened.review(&CATALOG, &[]);
    assert!(report.error.is_none() && report.blocked(ZIP));
    for action in [Action::Install, Action::Upgrade] {
        assert!(
            reopened
                .begin(lookup(ZIP).unwrap(), action, &before(ZIP, action))
                .is_err()
        );
    }
}

#[test]
fn audit_abrupt_worker_exit_keeps_running_record_until_target_is_confirmed() {
    const CHILD: &str = "DAHAGORAE_HF4_EXIT_AFTER_PID";
    if let Some(path) = std::env::var_os(CHILD) {
        let dir = PathBuf::from(path);
        assert!(dir.starts_with(std::env::temp_dir()) && dir.join("mock-only").is_file());
        let ticket = stage(&dir, ZIP, Action::Upgrade);
        ticket.started(std::process::id());
        // Only the isolated test child exits. Skip both finish() and destructors.
        std::process::exit(71);
    }
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(dir.join("mock-only"), b"").unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "recovery::tests::audit_abrupt_worker_exit_keeps_running_record_until_target_is_confirmed"])
        .env(CHILD, dir)
        .spawn()
        .unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(71));
    let entry = &read(dir)["entries"][0];
    assert_eq!(entry["stage"]["running"]["pid"], child.id());
    assert!(entry["stage"]["running"]["created"].as_u64().unwrap() > 0);
    assert!(matches!(
        windows::process(child.id()),
        Some(Process::Exited)
    ));
    for version in [None, Some("8.02")] {
        let reopened = reopen(dir, version, false, false);
        assert!(reopened.review(&CATALOG, &[]).blocked(ZIP));
        for action in [Action::Install, Action::Upgrade] {
            assert!(
                reopened
                    .begin(lookup(ZIP).unwrap(), action, &before(ZIP, action))
                    .is_err()
            );
        }
    }
    // The PID really did exit, but even a matching version cannot tell us
    // whether the lost exit was 0 or 3010.
    let held = reopen(dir, Some("8.03"), false, false).review(&CATALOG, &[]);
    assert!(held.error.is_none() && held.blocked(ZIP));
    assert_eq!(read(dir)["entries"].as_array().unwrap().len(), 1);
    let ready = reopen(dir, Some("8.03"), false, true).review(&CATALOG, &[]);
    assert!(ready.error.is_none() && ready.items.is_empty());
    assert!(read(dir)["entries"].as_array().unwrap().is_empty());
}

#[test]
fn crashed_waiter_must_check_both_exit_and_new_registration() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let pending = stage(dir, ZIP, Action::Upgrade);
    pending
        .change(|e| {
            e.stage = Stage::Running {
                pid: 17,
                created: 1000,
            }
        })
        .unwrap();
    drop(pending);
    for (running, version) in [(true, Some("8.03")), (false, None), (false, Some("8.02"))] {
        assert!(
            reopen(dir, version, running, false)
                .review(&CATALOG, &[])
                .blocked(ZIP)
        );
    }
    let no_receipt = reopen(dir, Some("8.03"), false, false).review(&CATALOG, &[]);
    assert!(no_receipt.error.is_none() && no_receipt.blocked(ZIP));
    assert!(
        reopen(dir, Some("8.02"), false, true)
            .review(&CATALOG, &[])
            .blocked(ZIP)
    );
    let ended = reopen(dir, Some("8.03"), false, true).review(&CATALOG, &[]);
    assert!(!ended.blocked(ZIP));
    assert!(read(dir)["entries"].as_array().unwrap().is_empty());
}

#[test]
fn rc01_target_alone_cannot_clear_a_lost_exit_by_scan_or_registration() {
    for scan in [false, true] {
        for boot_known in [true, false] {
            let temp = tempfile::tempdir().unwrap();
            let dir = temp.path();
            let ticket = stage(dir, ZIP, Action::Upgrade);
            ticket
                .change(|e| {
                    if !boot_known {
                        e.boot = None;
                    }
                    e.stage = Stage::Running {
                        pid: 17,
                        created: 1000,
                    };
                })
                .unwrap();
            drop(ticket);
            let original = read(dir);
            let store = reopen(dir, (!scan).then_some("8.03"), false, false);
            let scanned = scan
                .then(|| fresh(ZIP, "8.03"))
                .into_iter()
                .collect::<Vec<_>>();
            let report = store.review(&CATALOG, &scanned);
            assert!(
                report.error.is_none() && report.blocked(ZIP),
                "scan={scan} boot_known={boot_known}"
            );
            assert_eq!(report.items[0].installed.as_deref(), Some("8.03"));
            assert!(!report.items[0].running && !report.items[0].reboot);
            let dto = serde_json::to_value(&report).unwrap();
            assert_eq!(dto["items"][0]["exitUnconfirmed"], true);
            assert!(report.check(&[ZIP.into()]).is_err());
            assert!(report.check(&["Git.Git".into()]).is_ok());
            for action in [Action::Install, Action::Upgrade] {
                assert!(
                    store
                        .begin(lookup(ZIP).unwrap(), action, &before(ZIP, action))
                        .is_err()
                );
            }
            assert_eq!(read(dir), original);
            let restarted = reopen(dir, Some("8.04"), false, true);
            assert_eq!(restarted.review(&CATALOG, &[]).blocked(ZIP), !boot_known);
            if !boot_known {
                let token = report.items[0].release_token.as_deref().unwrap();
                assert!(store.release(&CATALOG, token, false).is_err());
                assert!(
                    store
                        .release(&CATALOG, token, true)
                        .unwrap()
                        .items
                        .is_empty()
                );
            }
            assert_eq!(read(dir)["entries"], serde_json::json!([]));
        }
    }
}

#[test]
fn rc01_reused_pid_is_neither_a_live_installer_nor_an_exit_receipt() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let ticket = stage(dir, ZIP, Action::Upgrade);
    ticket
        .change(|e| {
            e.stage = Stage::Running {
                pid: 17,
                created: 999,
            }
        })
        .unwrap();
    drop(ticket);
    // The process with PID 17 has creation time 1000 in this snapshot.
    let report = reopen(dir, Some("8.03"), true, false).review(&CATALOG, &[]);
    assert!(report.error.is_none() && report.blocked(ZIP));
    assert!(!report.items[0].running);
    assert!(report.check(&["Git.Git".into()]).is_ok());
    assert!(
        reopen(dir, Some("8.03"), true, true)
            .review(&CATALOG, &[])
            .items
            .is_empty()
    );
}

#[test]
fn rc01_a_recorded_zero_and_a_missing_exit_have_distinct_release_conditions() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    stage(dir, ZIP, Action::Upgrade).exited(false);
    let lost = stage(dir, "Git.Git", Action::Upgrade);
    lost.change(|e| {
        e.stage = Stage::Running {
            pid: 11,
            created: 1000,
        }
    })
    .unwrap();
    drop(lost);
    let store = reopen(dir, Some("8.03"), false, false);
    let report = store.review(&CATALOG, &[]);
    assert!(report.error.is_none() && !report.blocked(ZIP));
    assert!(report.blocked("Git.Git"));
    assert_eq!(read(dir)["entries"][0]["id"], "Git.Git");
    let token = report.items[0].release_token.as_deref().unwrap();
    assert!(store.release(&CATALOG, token, false).is_err());
    assert!(store.release(&CATALOG, "stale", true).is_err());
    assert!(
        store
            .release(&CATALOG, token, true)
            .unwrap()
            .items
            .is_empty()
    );
    assert!(store.release(&CATALOG, token, true).is_err());
}

#[test]
fn explicit_release_rejects_a_stale_token_after_another_review_resolves_the_job() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    stage(dir, ZIP, Action::Install).exited(false);
    let report = isolated(dir).review(&CATALOG, &[]);
    let token = report.items[0].release_token.as_ref().unwrap();
    assert!(
        !reopen(dir, Some("8.03"), false, false)
            .review(&CATALOG, &[])
            .blocked(ZIP)
    );
    assert!(isolated(dir).release(&CATALOG, token, true).is_err());
}
struct Timeout<'a> {
    root: &'a Path,
    starts: AtomicUsize,
}
impl UtilityPort for Timeout<'_> {
    async fn inspect(&self, app: &App) -> Availability {
        Availability {
            id: app.id.clone(),
            package: Some(app.id.clone()),
            state: State::Missing,
            installed: None,
            latest: Some("8.03".into()),
            note: String::new(),
        }
    }
    async fn install(
        &self,
        app: &App,
        action: Action,
        before: &Availability,
        _: &mut InstallProgress<'_>,
    ) -> InstallResult {
        isolated(self.root)
            .protect(app, action, before, |_| async {
                self.starts.fetch_add(1, Ordering::SeqCst);
                InstallResult::TimedOut(InstallerReceipt::default())
            })
            .await
    }
}

#[tokio::test]
async fn hf4_timeout_does_not_launch_again_after_reopening_the_same_directory() {
    let dir = tempfile::tempdir().unwrap();
    let session = || Timeout {
        root: dir.path(),
        starts: AtomicUsize::default(),
    };
    let queue = || Queue::new(&[ZIP.into()], Mode::Ensure).unwrap();
    {
        let port = session();
        let mut first = queue();
        first.run(&port, || false, |_| {}).await;
        assert_eq!(port.starts.load(Ordering::SeqCst), 1);
        assert_eq!(first.jobs[0].phase, Phase::TimedOut);
        assert!(queue().following(Some(&mut first), None).is_err());
    }
    let fresh = session();
    let mut next = queue().following(None, None).unwrap();
    next.run(&fresh, || false, |_| {}).await;
    eprintln!(
        "same session blocked; after reopening files={} new installer calls={}",
        fresh.root.read_dir().unwrap().count(),
        fresh.starts.load(Ordering::SeqCst)
    );
    assert_eq!(fresh.starts.load(Ordering::SeqCst), 0);
    assert_eq!(next.jobs[0].phase, Phase::Stopped);
    assert!(fresh.root.join(storage::NAME).is_file());
}

fn before(id: &str, action: Action) -> Availability {
    Availability {
        id: id.into(),
        package: Some(id.into()),
        installed: (action == Action::Upgrade).then(|| "8.02".into()),
        state: if action == Action::Install {
            State::Missing
        } else {
            State::Update
        },
        latest: Some("8.03".into()),
        note: r"C:\Temp\private.txt --silent".into(),
    }
}

fn fresh(id: &str, version: &str) -> Availability {
    Availability {
        state: State::Current,
        installed: Some(version.into()),
        latest: Some(version.into()),
        ..before(id, Action::Install)
    }
}

fn reopen(dir: &Path, version: Option<&str>, running: bool, restarted: bool) -> Recovery {
    Recovery {
        directory: Some(dir.into()),
        evidence: Arc::new(Fake {
            version: version.map(str::to_owned),
            running,
            restarted,
        }),
    }
}

fn stage(dir: &Path, id: &str, action: Action) -> Ticket {
    isolated(dir)
        .begin(lookup(id).unwrap(), action, &before(id, action))
        .unwrap()
}

fn read(dir: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(dir.join(storage::NAME)).unwrap()).unwrap()
}

#[tokio::test]
async fn audit_a_changed_catalog_cannot_count_an_unchanged_or_lower_version_as_verified() {
    for (action, observed, reboot) in [
        (Action::Upgrade, "8.02", false),
        (Action::Upgrade, "8.01", true),
        (Action::Install, "8.02", false),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let store = isolated(dir);
        let old = before(ZIP, action);
        let result = store
            .protect(lookup(ZIP).unwrap(), action, &old, |ticket| async move {
                ticket.exited(reboot);
                // The catalog now calls the old version current. The durable target was 8.03.
                InstallResult::Verified(fresh(ZIP, observed), reboot)
            })
            .await;
        assert!(
            if reboot {
                matches!(
                    result,
                    InstallResult::Reboot(Restart::PendingVerification, _)
                )
            } else {
                matches!(result, InstallResult::Unconfirmed(_))
            },
            "{result:?}"
        );
        let guard = reopen(dir, Some(observed), false, false).review(&CATALOG, &[]);
        assert!(guard.blocked(ZIP));
        assert_eq!(guard.items[0].reboot, reboot);
        assert!(
            reopen(dir, Some("8.03"), false, true)
                .review(&CATALOG, &[])
                .items
                .is_empty()
        );
    }
}

#[tokio::test]
async fn recovery_writes_minimal_state_before_dispatch_and_removes_confirmed_results() {
    for action in [Action::Install, Action::Upgrade] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let store = isolated(dir);
        assert!(store.review(&CATALOG, &[]).items.is_empty());
        assert_eq!(dir.read_dir().unwrap().count(), 0);
        let old = before(ZIP, action);
        let result = store
            .protect(lookup(ZIP).unwrap(), action, &old, |ticket| async move {
                let data = read(dir);
                let e = &data["entries"][0];
                assert_eq!(data["schema"], 1);
                assert_eq!(e["id"], ZIP);
                assert_eq!(e["action"], serde_json::to_value(action).unwrap());
                assert_eq!(
                    e["before"],
                    if action == Action::Install {
                        serde_json::Value::Null
                    } else {
                        "8.02".into()
                    }
                );
                assert_eq!(e["target"], "8.03");
                assert_eq!(e["stage"], "starting");
                assert_eq!(e["reboot"], false);
                assert!(e["started"].as_u64().unwrap() > 0);
                assert_eq!(e["attempt"].as_str().unwrap().len(), 32);
                assert!(
                    !data.to_string().contains("private.txt")
                        && !data.to_string().contains("silent")
                );
                let other = isolated(dir);
                assert!(
                    other
                        .begin(lookup(ZIP).unwrap(), action, &before(ZIP, action))
                        .is_err()
                );
                assert!(other.review(&CATALOG, &[]).error.is_some());
                ticket.exited(false);
                InstallResult::Verified(fresh(ZIP, "8.03"), false)
            })
            .await;
        assert!(matches!(result, InstallResult::Verified(_, false)));
        assert_eq!(read(dir)["entries"], serde_json::json!([]));
        assert!(
            isolated(dir)
                .review(&CATALOG, &[])
                .check(&[ZIP.into()])
                .is_ok()
        );
        assert_eq!(dir.read_dir().unwrap().count(), 2);
    }
}

#[test]
fn crashed_before_pid_or_during_launch_never_expires_or_runs_a_command() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let attempt = stage(dir, ZIP, Action::Install);
    attempt.change(|e| e.started = 1).unwrap();
    drop(attempt); // no finish callback
    let store = reopen(dir, Some("8.03"), false, false);
    assert!(store.review(&CATALOG, &[]).blocked(ZIP));
    let report = isolated(dir).review(&CATALOG, &[]);
    assert_eq!(report.items.len(), 1);
    assert!(report.check(&[ZIP.into()]).is_err());
    assert!(report.check(&["Valve.Steam".into()]).is_ok());
    assert!(
        isolated(dir)
            .begin(
                lookup(ZIP).unwrap(),
                Action::Upgrade,
                &before(ZIP, Action::Upgrade)
            )
            .is_err()
    );
    let token = report.items[0].release_token.as_deref().unwrap();
    assert!(store.release(&CATALOG, token, false).is_err());
    assert!(store.release(&CATALOG, "stale", true).is_err());
    assert!(
        store
            .release(&CATALOG, token, true)
            .unwrap()
            .items
            .is_empty()
    );
    drop(stage(dir, ZIP, Action::Install));
    assert!(store.release(&CATALOG, token, true).is_err());
}

#[test]
fn running_setup_survives_host_crash_even_if_registration_appears_and_blocks_manual_release() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let ticket = stage(dir, ZIP, Action::Install);
    ticket
        .change(|e| {
            e.stage = Stage::Running {
                pid: 123,
                created: 1000,
            }
        })
        .unwrap();
    drop(ticket);
    let token = read(dir)["entries"][0]["attempt"]
        .as_str()
        .unwrap()
        .to_owned();
    for v in [None, Some("8.03")] {
        let store = reopen(dir, v, true, false);
        let report = store.review(&CATALOG, &[fresh(ZIP, "8.03")]);
        assert!(report.items[0].running && report.items[0].release_token.is_none());
        assert!(!report.items[0].exit_unconfirmed);
        assert!(report.check(&["Git.Git".into()]).is_err());
        assert!(store.release(&CATALOG, &token, true).is_err());
        assert!(
            store
                .begin(
                    lookup("Git.Git").unwrap(),
                    Action::Install,
                    &before("Git.Git", Action::Install)
                )
                .is_err()
        );
    }
    assert!(
        reopen(dir, None, false, false)
            .review(&CATALOG, &[])
            .blocked(ZIP)
    );
    assert!(
        reopen(dir, Some("8.03"), false, true)
            .review(&CATALOG, &[])
            .items
            .is_empty()
    );
}

#[test]
fn detached_waiter_records_late_exit_and_only_a_verified_target_clears_a_hold() {
    for restart in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let worker = stage(dir, ZIP, Action::Upgrade);
        let waiter = worker.clone();
        worker
            .finish(&InstallResult::TimedOut(InstallerReceipt::default()))
            .unwrap();
        drop(worker);
        let other = isolated(dir);
        assert_eq!(other.review(&CATALOG, &[]).error, Some(BUSY));
        waiter.exited(restart);
        drop(waiter);
        for version in [None, Some("8.02"), Some("7.9"), Some("8.03-beta")] {
            let store = reopen(dir, version, false, false);
            let report = store.review(&CATALOG, &[]);
            assert_eq!(report.items.len(), 1);
            assert_eq!(report.items[0].reboot, restart);
            assert!(report.blocked(ZIP));
        }
        let verified = reopen(dir, Some("8.03.0"), false, false).review(&CATALOG, &[]);
        assert_eq!(verified.blocked(ZIP), restart);
        if restart {
            assert!(verified.items[0].release_token.is_none());
            assert!(
                reopen(dir, None, false, true)
                    .review(&CATALOG, &[])
                    .blocked(ZIP)
            );
            assert!(
                reopen(dir, Some("8.04"), false, true)
                    .review(&CATALOG, &[])
                    .items
                    .is_empty()
            );
        }
    }
}

#[test]
fn reboot_flags_survive_normal_app_restart_for_verified_and_unverified_results() {
    for result in [
        InstallResult::Verified(fresh(ZIP, "8.03"), true),
        InstallResult::Reboot(Restart::PendingVerification, "설치 확인 필요".into()),
        InstallResult::Reboot(Restart::BeforeInstall, "재부팅 필요".into()),
        InstallResult::Reboot(Restart::Initiated, "재부팅 중".into()),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        stage(dir, ZIP, Action::Install).finish(&result).unwrap();
        let same = reopen(dir, Some("8.03"), false, false).review(&CATALOG, &[]);
        assert!(same.items[0].reboot && same.blocked(ZIP));
        assert!(!same.items[0].exit_unconfirmed);
        let missing = reopen(dir, None, false, true).review(&CATALOG, &[]);
        assert!(missing.blocked(ZIP) && !missing.items[0].reboot);
        let ok = reopen(dir, Some("8.03"), false, true).review(&CATALOG, &[]);
        assert!(ok.items.is_empty() && ok.error.is_none());
    }
}

#[test]
fn failure_cancelled_and_denied_are_terminal_and_do_not_persist_logs() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    for result in [
        InstallResult::Failed("원문".into()),
        InstallResult::Denied("권한".into()),
        InstallResult::Dismissed("취소".into()),
        InstallResult::Cancelled,
        InstallResult::ManualDownload("검증 실패".into()),
        InstallResult::AlreadyCurrent(fresh(ZIP, "8.03")),
    ] {
        stage(dir, ZIP, Action::Install).finish(&result).unwrap();
        assert!(
            isolated(dir)
                .review(&CATALOG, &[])
                .check(&[ZIP.into()])
                .is_ok()
        );
        assert_eq!(read(dir)["entries"], serde_json::json!([]));
    }
}

#[tokio::test]
async fn corrupt_missing_truncated_and_old_files_veto_execution_until_confirmed_reset() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let store = isolated(dir);
    drop(stage(dir, ZIP, Action::Install));
    let original = read(dir);
    let mut absent = original.clone();
    absent["entries"][0]
        .as_object_mut()
        .unwrap()
        .remove("before");
    let mut prior = original.clone();
    prior["schema"] = 0.into();
    let mut path = original.clone();
    path["entries"][0]["id"] = r"..\Tool.exe".into();
    let mut missing_row = original.clone();
    missing_row["entries"] = serde_json::json!([]);
    for broken in [
        Some(absent.to_string()),
        Some(prior.to_string()),
        Some(path.to_string()),
        Some(missing_row.to_string()),
        Some("{".into()),
        None,
    ] {
        let file = dir.join(storage::NAME);
        if let Some(broken) = broken {
            std::fs::write(&file, broken).unwrap();
        } else {
            std::fs::remove_file(&file).unwrap();
        }
        let issue = store.review(&CATALOG, &[]);
        assert!(issue.error.is_some() && issue.blocked("Git.Git"));
        let token = issue.reset_token.unwrap();
        let result = store
            .protect(
                lookup(ZIP).unwrap(),
                Action::Install,
                &before(ZIP, Action::Install),
                |_| async { panic!("untrusted state must not dispatch") },
            )
            .await;
        assert!(matches!(result, InstallResult::Protected(_)));
        assert!(store.release(&CATALOG, &token, false).is_err());
        assert!(store.release(&CATALOG, "different", true).is_err());
        assert!(
            store
                .release(&CATALOG, &token, true)
                .unwrap()
                .items
                .is_empty()
        );
        assert!(isolated(dir).review(&CATALOG, &[]).error.is_none());
    }
}

// Keep reads available but deny atomic replacement only in this temp directory.
fn deny_replace(dir: &Path) -> std::fs::File {
    use ::windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(dir.join(storage::NAME))
        .unwrap()
}

#[test]
fn failed_atomic_replace_keeps_last_durable_veto_and_reports_the_write_error() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let ticket = stage(dir, ZIP, Action::Install);
    let original = read(dir);
    let reader = deny_replace(dir);
    ticket.exited(false);
    assert!(
        ticket
            .finish(&InstallResult::Unconfirmed("재조회 실패".into()))
            .is_err()
    );
    assert_eq!(read(dir), original);
    drop(reader);
    drop(ticket);
    assert_eq!(read(dir), original);
    assert!(isolated(dir).review(&CATALOG, &[]).blocked(ZIP));
}

#[test]
fn rc01_late_3010_with_a_failed_atomic_replace_preserves_the_durable_veto() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let ticket = stage(dir, ZIP, Action::Upgrade);
    ticket.started(std::process::id());
    let waiter = ticket.clone();
    let receipt = InstallerReceipt::default();
    ticket
        .finish(&InstallResult::TimedOut(receipt.clone()))
        .unwrap();
    drop(ticket);
    let running = read(dir);
    assert!(running["entries"][0]["stage"]["running"].is_object());
    // Deny atomic replacement in this temporary directory until the last
    // waiter has exited. The original queue cannot retry the write now.
    let reader = deny_replace(dir);
    waiter.exited(crate::installer::record_exit(&receipt, 3010));
    drop(waiter);
    drop(reader);
    assert_eq!(receipt.outcome(), Some((3010, true)));
    assert_eq!(read(dir), running);
    let store = reopen(dir, Some("8.03"), false, false);
    let report = store.review(&CATALOG, &[]);
    eprintln!(
        "late 3010, persist denied, held={} records={}",
        report.blocked(ZIP),
        read(dir)["entries"].as_array().unwrap().len()
    );
    assert!(report.error.is_none() && report.blocked(ZIP));
    assert!(report.items[0].exit_unconfirmed && !report.items[0].reboot);
    assert!(report.check(&[ZIP.into()]).is_err());
    assert_eq!(read(dir), running);
    assert!(
        reopen(dir, Some("8.02"), false, true)
            .review(&CATALOG, &[])
            .blocked(ZIP)
    );
    assert!(
        reopen(dir, Some("8.03"), false, true)
            .review(&CATALOG, &[])
            .items
            .is_empty()
    );
}

#[test]
fn rc01_foreground_finish_retries_a_transient_3010_write_failure() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let ticket = stage(dir, ZIP, Action::Upgrade);
    ticket.started(std::process::id());
    let running = read(dir);
    let reader = deny_replace(dir);
    ticket.exited(true);
    assert_eq!(read(dir), running);
    drop(reader);
    ticket
        .finish(&InstallResult::Verified(fresh(ZIP, "8.03"), true))
        .unwrap();
    drop(ticket);
    let report = reopen(dir, Some("8.03"), false, false).review(&CATALOG, &[]);
    assert!(report.blocked(ZIP) && report.items[0].reboot);
    assert!(report.items[0].release_token.is_none());
    assert_eq!(read(dir)["entries"][0]["stage"], "exited");
}

#[test]
fn rc01_last_waiter_retries_a_transient_exit_write_before_unlocking() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let ticket = stage(dir, ZIP, Action::Upgrade);
    ticket.started(std::process::id());
    let waiter = ticket.clone();
    let receipt = InstallerReceipt::default();
    ticket
        .finish(&InstallResult::TimedOut(receipt.clone()))
        .unwrap();
    drop(ticket);
    let reader = deny_replace(dir);
    waiter.exited(crate::installer::record_exit(&receipt, 3010));
    assert!(read(dir)["entries"][0]["stage"]["running"].is_object());
    drop(reader);
    assert_eq!(isolated(dir).review(&CATALOG, &[]).error, Some(BUSY));
    drop(waiter);
    let report = reopen(dir, Some("8.03"), false, false).review(&CATALOG, &[]);
    assert!(report.error.is_none() && report.blocked(ZIP));
    assert!(report.items[0].reboot && report.items[0].release_token.is_none());
    assert_eq!(read(dir)["entries"][0]["stage"], "exited");
}

#[test]
fn rc01_only_the_original_live_ticket_can_recover_a_missing_initial_boot_stamp() {
    struct TransientBoot(AtomicUsize);
    impl Evidence for TransientBoot {
        fn boot(&self) -> Option<String> {
            (self.0.fetch_add(1, Ordering::SeqCst) > 0).then(|| BOOT.into())
        }
        fn restarted(&self, _: &Entry) -> Option<bool> {
            None
        }
        fn process(&self, _: u32) -> Option<Process> {
            None
        }
        fn installed(&self, _: &App) -> Option<String> {
            None
        }
    }
    for received in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let evidence = Arc::new(TransientBoot(AtomicUsize::new(0)));
        let store = Recovery {
            directory: Some(dir.to_owned()),
            evidence: evidence.clone(),
        };
        let ticket = store
            .begin(
                lookup(ZIP).unwrap(),
                Action::Upgrade,
                &before(ZIP, Action::Upgrade),
            )
            .unwrap();
        assert!(read(dir)["entries"][0]["boot"].is_null());
        if received {
            ticket.exited(true);
        }
        drop(ticket);
        let same = reopen(dir, Some("8.03"), false, false).review(&CATALOG, &[]);
        assert!(same.error.is_none() && same.blocked(ZIP));
        let restarted = reopen(dir, Some("8.03"), false, true);
        let report = restarted.review(&CATALOG, &[]);
        if received {
            assert_eq!(evidence.0.load(Ordering::SeqCst), 2);
            assert!(same.items[0].reboot && !report.blocked(ZIP));
        } else {
            // No callback. Never substitute a different session's boot time.
            assert!(report.blocked(ZIP));
            assert!(read(dir)["entries"][0]["boot"].is_null());
        }
    }
}

#[tokio::test]
async fn rc01_failed_final_write_reports_storage_error_and_never_claims_success() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    for reboot in [false, true] {
        let folder = dir.join(reboot.to_string());
        let mut reader = None;
        let result = isolated(&folder)
            .protect(
                lookup(ZIP).unwrap(),
                Action::Upgrade,
                &before(ZIP, Action::Upgrade),
                |ticket| {
                    ticket.started(std::process::id());
                    reader = Some(deny_replace(&folder));
                    ticket.exited(reboot);
                    async move { InstallResult::Verified(fresh(ZIP, "8.03"), reboot) }
                },
            )
            .await;
        drop(reader);
        match result {
            InstallResult::Reboot(Restart::PendingVerification, msg) if reboot => {
                assert!(msg.contains(ERROR))
            }
            InstallResult::Stop(msg) if !reboot => assert!(msg.contains(ERROR)),
            other => panic!("unexpected result {other:?}"),
        }
        assert!(read(&folder)["entries"][0]["stage"]["running"].is_object());
        let status = reopen(&folder, Some("8.03"), false, false).review(&CATALOG, &[]);
        assert!(status.error.is_none() && status.blocked(ZIP));
    }
}

#[tokio::test]
async fn write_error_never_dispatches_even_if_the_app_is_missing() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let file = dir.join("not-a-directory");
    std::fs::write(&file, b"untouched").unwrap();
    let store = isolated(&file);
    let result = store
        .protect(
            lookup(ZIP).unwrap(),
            Action::Install,
            &before(ZIP, Action::Install),
            |_| async { panic!("storage failure must veto the installer") },
        )
        .await;
    assert!(matches!(result,InstallResult::Protected(s) if s.contains("기록")));
    assert_eq!(std::fs::read(&file).unwrap(), b"untouched");
}

#[test]
fn partial_batch_and_changed_catalog_keep_only_the_unresolved_ids() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let old = CATALOG
        .merged(br#"[{"id":"Test.Tool","name":"Old tool"}]"#)
        .unwrap();
    let edited = CATALOG
        .merged(br#"[{"id":"test.tool","name":"New tool"}]"#)
        .unwrap();
    let store = isolated(dir);
    let ticket = store
        .begin(
            old.lookup("Test.Tool").unwrap(),
            Action::Install,
            &before("Test.Tool", Action::Install),
        )
        .unwrap();
    ticket.exited(false);
    ticket
        .finish(&InstallResult::Unconfirmed("확인".into()))
        .unwrap();
    drop(ticket);
    stage(dir, "Git.Git", Action::Upgrade)
        .finish(&InstallResult::Failed("실패".into()))
        .unwrap();
    let other = stage(dir, ZIP, Action::Install);
    other.exited(false);
    drop(other);
    let remaining = store.review(&CATALOG, &[fresh("Test.Tool", "8.03"), fresh(ZIP, "8.03")]);
    assert_eq!(remaining.items.len(), 1);
    assert!(remaining.blocked("Test.Tool") && !remaining.blocked(ZIP));
    let changed = store.review(&edited, &[]);
    assert_eq!(changed.items[0].id, "test.tool");
    assert!(changed.check(&["test.tool".into()]).is_err());
    let mut uncertain = fresh("test.tool", "8.03");
    for state in [
        State::Unknown,
        State::Unlinked,
        State::Unavailable,
        State::Missing,
        State::Update,
    ] {
        uncertain.state = state;
        assert!(
            store
                .review(&edited, std::slice::from_ref(&uncertain))
                .blocked("test.tool")
        );
    }
    assert!(
        store
            .review(&edited, &[fresh("test.tool", "8.03")])
            .items
            .is_empty()
    );
}

#[test]
fn a_signed_fallback_needs_its_own_confirmed_target_and_exit() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let ticket = stage(dir, ZIP, Action::Install);
    ticket.exited(false);
    ticket.fallback("8.07").unwrap();
    assert_eq!(read(dir)["entries"][0]["stage"], "starting");
    ticket.exited(false);
    drop(ticket);
    assert!(
        reopen(dir, Some("8.03"), false, false)
            .review(&CATALOG, &[])
            .blocked(ZIP)
    );
    assert!(
        reopen(dir, Some("8.07"), false, false)
            .review(&CATALOG, &[])
            .items
            .is_empty()
    );
}
