use super::*;
use dahagorae_core::utility::{CATALOG, Decision, Mode, Phase, Queue, UtilityPort, decide, lookup};
use std::sync::Mutex;

const KAKAO: &str = "Kakao.KakaoTalk";

#[test]
fn second_audit_malformed_versions_never_authorize_a_run() {
    let id = "Bandisoft.Bandizip";
    let app = lookup(id).unwrap();
    let mut failures = Vec::new();
    for bad in ["8..03", ".8.03", "8.03.", "8...03", "8.+3", "8.-3"] {
        for (installed, offer) in [(bad, "8.04"), ("8.03", bad)] {
            let line = format!("Bandizip {id} {installed} {offer} winget");
            let status = interpret(app, id, offer.into(), 0, &line);
            let runs = [Mode::Ensure, Mode::Updates]
                .map(|mode| matches!(decide(mode, &status), Decision::Run(_)));
            if status.state != State::Unknown || runs != [false, false] {
                failures.push((line, status.state, runs));
            }
        }
        let show = format!("Bandizip [{id}]\nVersion\n-------\n{bad}\n8.02");
        if latest_version(&show, id).is_some() {
            failures.push((format!("show {bad}"), State::Unknown, [false; 2]));
        }
    }
    assert!(
        failures.is_empty(),
        "(row, state, run ensure/updates): {failures:?}"
    );
}

#[test]
fn second_audit_numeric_and_named_versions_keep_exact_matches_and_real_offers() {
    let id = "Git.Git";
    let app = lookup(id).unwrap();
    for version in [
        "8.04",
        "2026.12.24",
        "2.51.0.windows.1",
        "v2.0.0-rc.1",
        "8.03+1",
        "2026b",
        "1.0_x64",
    ] {
        let show = format!("Git [{id}]\nVersion\n-------\n{version}");
        assert_eq!(latest_version(&show, id).as_deref(), Some(version));
        let parse = |cells: &str| {
            interpret(
                app,
                id,
                version.into(),
                0,
                &format!("Git {id} {cells} winget"),
            )
        };
        assert_eq!(parse(version).state, State::Current);
        let update = parse(&format!("1.0 {version}"));
        assert_eq!(update.state, State::Update, "{version}");
        for mode in [Mode::Ensure, Mode::Updates] {
            assert_eq!(decide(mode, &update), Decision::Run(Action::Upgrade));
        }
    }
}

#[test]
fn audit_newer_offer_after_catalog_change_wins_over_a_stale_current_label() {
    let id = "Bandisoft.Bandizip";
    let app = lookup(id).unwrap();
    let inspect = |latest: &str, line: &str| {
        interpret(app, id, latest.into(), 0, &format!("Bandizip {id} {line}"))
    };
    let fresh = inspect("8.03", "8.03 8.04 winget");
    assert_eq!(fresh.state, State::Update, "{fresh:?}");
    assert_eq!(fresh.latest.as_deref(), Some("8.04"));
    assert_eq!(inspect("8.02", "8.03 8.02 winget").state, State::Installed);
    assert_eq!(inspect("8.03", "8.03 winget").state, State::Current);
    assert_eq!(inspect("8.04", "8.03 8.04 winget").state, State::Update);
}

#[test]
fn audit_conflicting_version_cells_cannot_authorize_an_upgrade() {
    let id = "Bandisoft.Bandizip";
    let mut unexpected = vec![];
    for cells in [
        "8.03 8.02-beta winget",
        "8.03 8.04 winget\nOther Bandisoft.Bandizip",
    ] {
        let item = interpret(
            lookup(id).unwrap(),
            id,
            "8.04".into(),
            0,
            &format!("Bandizip {id} {cells}"),
        );
        if item.state != State::Unknown
            || [Mode::Ensure, Mode::Updates]
                .into_iter()
                .any(|mode| matches!(decide(mode, &item), Decision::Run(_)))
        {
            unexpected.push((cells, item.state));
        }
    }
    assert!(unexpected.is_empty(), "{unexpected:?}");
}

#[test]
fn audit_a_missing_registered_directory_is_not_an_installed_or_missing_app() {
    use dahagorae_core::settings::Value;
    let temp = tempfile::tempdir().unwrap();
    let existing = temp.path().join("다른 설치 위치");
    std::fs::create_dir(&existing).unwrap();
    let missing = temp.path().join("missing");
    let read = |path: Option<&std::path::Path>| {
        Registration::read(|key| match key {
            "DisplayVersion" => Value::text("26.11"),
            "InstallLocation" => {
                path.map_or_else(Value::missing, |p| Value::text(p.display().to_string()))
            }
            _ => Value::missing(),
        })
    };
    for location in [Some(existing.as_path()), None] {
        assert_eq!(read(location).unwrap().version.as_deref(), Some("26.11"));
    }
    assert!(
        read(Some(&missing)).is_err(),
        "a stale uninstall entry was accepted"
    );
    let query = interpret(lookup(KAKAO).unwrap(), KAKAO, "26.12".into(), NOT_FOUND, "");
    let uncertain = reconcile(query, read(Some(&missing)).map(Some));
    assert_eq!(uncertain.state, State::Unknown);
    assert!(uncertain.package.is_none() && uncertain.installed.is_none());
    assert!(
        !uncertain
            .note
            .contains(&missing.to_string_lossy().to_string())
    );
    for mode in [Mode::Ensure, Mode::Updates] {
        assert!(matches!(decide(mode, &uncertain), Decision::Fail(_)));
    }
    assert!(!missing.exists());
}

#[test]
fn audit_linked_package_with_an_unverifiable_folder_cannot_run_or_clear_a_hold() {
    use dahagorae_core::settings::Value;
    let id = "Bandisoft.Bandizip";
    let app = lookup(id).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let deleted = dir.path().join("deleted");
    for (installed, offer, expected) in [
        ("8.03", "", State::Current),
        ("8.02", "8.03", State::Update),
        ("8.04", "", State::Installed),
    ] {
        let item = interpret(
            app,
            id,
            "8.03".into(),
            0,
            &format!("Bandizip {id} {installed} {offer} winget"),
        );
        assert_eq!(item.state, expected);
        // A missing optional field by itself must not veto an exact WinGet match.
        assert_eq!(reconcile(item.clone(), Ok(None)).state, expected);
        for location in [Value::text(deleted.display().to_string()), Value::unknown()] {
            let registration = Registration::read(|field| match field {
                "InstallLocation" => location.clone(),
                "DisplayVersion" => Value::text(installed),
                _ => Value::missing(),
            });
            let result = reconcile(item.clone(), registration.map(Some));
            assert_eq!(result.state, State::Unknown);
            assert!(result.installed.is_none() && result.package.is_none());
            assert!(matches!(
                after_exit(0, Ok(result.clone())),
                InstallResult::Unconfirmed(_)
            ));
            for mode in [Mode::Ensure, Mode::Updates] {
                assert!(matches!(decide(mode, &result), Decision::Fail(_)));
            }
        }
    }
}

#[test]
fn hf4_versioned_registration_preserves_architecture_suffix_without_prefix_guesses() {
    for (id, registered, unrelated) in [
        ("CPUID.CPU-Z", "CPUID CPU-Z 2.17 x64", "CPUID CPU-Z Backup"),
        (
            "TechPowerUp.GPU-Z",
            "TechPowerUp GPU-Z 2.69.0 (64-bit)",
            "TechPowerUp GPU-Z Tools",
        ),
        (
            "CrystalDewWorld.CrystalDiskMark",
            "CrystalDiskMark 8.0.6 x64",
            "CrystalDiskMark Addon",
        ),
        (
            "Git.Git",
            "Git version 2.51.0 (64-bit)",
            "Git version helper1",
        ),
    ] {
        let app = lookup(id).unwrap();
        assert_eq!(
            probe(app, registered, None, NOT_FOUND).state,
            State::Unlinked,
            "{id}"
        );
        assert!(!registered_name(app, unrelated), "{id}");
    }
}

fn probe(app: &App, name: &str, version: Option<&str>, code: u32) -> Availability {
    let status = interpret(app, &app.id, "26.0".into(), code, "");
    let record = registered_name(app, name).then(|| Registration {
        version: version.map(String::from),
    });
    reconcile(status, Ok(record))
}

#[test]
fn hf4_registration_separates_exact_unlinked_missing_and_lookup_errors() {
    let app = lookup(KAKAO).unwrap();
    for name in ["카카오톡", "KakaoTalk", "KAKAO TALK", "카카오톡 PC"] {
        for version in [Some("25.10"), None] {
            let item = probe(app, name, version, NOT_FOUND);
            assert_eq!(item.installed.as_deref(), version);
            assert!(item.package.is_none());
            assert_eq!(serde_json::to_value(item.state).unwrap(), "unlinked");
            for mode in [Mode::Ensure, Mode::Updates] {
                assert!(!matches!(
                    decide(mode, &item),
                    Decision::Fail(_) | Decision::Run(_)
                ));
            }
        }
    }
    for name in ["", "KakaoTalk Backup", "카카오톡 백업", "KakaoTalk Beta"] {
        let fresh = probe(app, name, Some("25"), NOT_FOUND);
        assert_eq!(fresh.state, State::Missing);
        assert_eq!(decide(Mode::Ensure, &fresh), Decision::Run(Action::Install));
        assert!(matches!(decide(Mode::Updates, &fresh), Decision::Skip(_)));
    }
    let offline = probe(app, "카카오톡", Some("25"), 0x80072ee7);
    assert_eq!(offline.state, State::Unavailable);
    assert_ne!(
        decide(Mode::Ensure, &offline),
        Decision::Run(Action::Install)
    );
    let ambiguous = probe(app, "KakaoTalk", None, 0);
    assert_eq!(ambiguous.state, State::Unknown);
    let offer = interpret(
        app,
        KAKAO,
        "26".into(),
        0,
        "KakaoTalk Kakao.KakaoTalk 25 26 winget",
    );
    assert_eq!(decide(Mode::Ensure, &offer), Decision::Run(Action::Upgrade));
}

#[derive(Default)]
struct Six {
    calls: Mutex<Vec<String>>,
    fail_once: bool,
}
impl UtilityPort for Six {
    async fn inspect(&self, app: &App) -> Availability {
        probe(app, "카카오톡", Some("25.10"), NOT_FOUND)
    }

    async fn install(
        &self,
        app: &App,
        action: Action,
        before: &Availability,
        _: &mut InstallProgress<'_>,
    ) -> InstallResult {
        let mut calls = self.calls.lock().unwrap();
        let first = !calls.contains(&app.id);
        calls.push(app.id.clone());
        assert_eq!(action, Action::Install);
        if self.fail_once && first && app.id == "Valve.Steam" {
            return InstallResult::Failed("실제 설치 오류".into());
        }
        InstallResult::Verified(
            Availability {
                state: State::Current,
                installed: before.latest.clone(),
                ..before.clone()
            },
            self.fail_once && app.id == "Discord.Discord",
        )
    }
}

#[tokio::test]
async fn hf4_six_apps_do_not_fail_or_retry_an_existing_unlinked_installation() {
    let ids = CATALOG
        .iter()
        .filter(|app| app.packs.contains(&"기본") || app.id == "CPUID.CPU-Z")
        .map(|a| a.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 6);
    for fail_once in [false, true] {
        let port = Six {
            fail_once,
            ..Six::default()
        };
        let mut batch = Queue::new(&ids, Mode::Ensure).unwrap();
        batch.run(&port, || false, |_| {}).await;
        let failed = batch
            .jobs
            .iter()
            .filter(|j| j.phase == Phase::Failed)
            .count();
        let completed = batch
            .jobs
            .iter()
            .filter(|j| j.phase == Phase::Succeeded)
            .count();
        let kakao = batch.jobs.iter().find(|j| j.id == KAKAO).unwrap();
        let calls = port.calls.lock().unwrap().clone();
        let retries = batch.retry_ids();
        eprintln!(
            "done={} completed={completed} failed={failed} Kakao={:?} state={:?} retries={retries:?} calls={calls:?}",
            batch.done,
            kakao.phase,
            kakao.version.as_ref().unwrap().state
        );
        assert_eq!(batch.done, 6);
        assert_eq!(calls.len(), 5);
        assert!(!calls.contains(&KAKAO.to_string()));
        assert_eq!(
            (completed, failed),
            (5 - usize::from(fail_once), usize::from(fail_once))
        );
        assert_eq!(serde_json::to_value(kakao.phase).unwrap(), "updateCheck");
        assert!(kakao.message.contains("WinGet") && kakao.message.contains("업데이트"));
        if !fail_once {
            assert!(retries.is_empty());
            continue;
        }
        assert_eq!(retries, ["Valve.Steam"]);
        let mut retry = Queue::new(&retries, Mode::Ensure)
            .unwrap()
            .following(Some(&mut batch), Some(1))
            .unwrap();
        retry.run(&port, || false, |_| {}).await;
        assert_eq!((retry.done, retry.retries), (6, 1));
        assert!(retry.reboot_required && retry.retry_ids().is_empty());
        assert!(retry.log.iter().any(|j| j.message == "실제 설치 오류"));
        assert_eq!(
            retry.jobs.iter().find(|j| j.id == KAKAO).unwrap().attempt,
            1
        );
        assert_eq!(
            retry
                .jobs
                .iter()
                .filter(|j| j.phase == Phase::Succeeded)
                .count(),
            5
        );
        assert_eq!(port.calls.lock().unwrap().len(), 6);
    }
}
