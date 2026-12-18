use dahagorae_core::utility::*;
use std::{
    collections::BTreeSet,
    sync::atomic::{AtomicUsize, Ordering},
    task::{Context, Poll, Waker},
};

fn ready(task: impl Future<Output = ()>) {
    let mut task = std::pin::pin!(task);
    let mut cx = Context::from_waker(Waker::noop());
    assert!(matches!(task.as_mut().poll(&mut cx), Poll::Ready(())));
}
#[derive(Default)]
struct Mock {
    starts: AtomicUsize,
    checks: AtomicUsize,
    stall: bool,
    cancelled_before_launch: bool,
}
fn availability(app: &App, state: State) -> Availability {
    Availability {
        id: app.id.clone(),
        package: None,
        state,
        installed: (state != State::Missing).then(|| "1".into()),
        latest: Some("2".into()),
        note: "조회 실패".into(),
    }
}
impl UtilityPort for Mock {
    async fn inspect(&self, app: &App) -> Availability {
        self.checks.fetch_add(1, Ordering::Relaxed);
        availability(
            app,
            match app.id.as_str() {
                "Git.Git" => State::Current,
                "Valve.Steam" => State::Update,
                "autoruns" => State::Unavailable,
                _ => State::Missing,
            },
        )
    }
    async fn install(
        &self,
        app: &App,
        action: Action,
        _: &Availability,
        _: &mut InstallProgress<'_>,
    ) -> InstallResult {
        if self.cancelled_before_launch {
            return InstallResult::Cancelled;
        }
        self.starts.fetch_add(1, Ordering::Relaxed);
        if self.stall {
            return InstallResult::Stop("진행 상태 확인 필요".into());
        }
        match app.id.as_str() {
            "Valve.Steam" => {
                assert_eq!(action, Action::Upgrade);
                InstallResult::Verified(availability(app, State::Current), true)
            }
            "procexp" => InstallResult::Failed("서명 불일치".into()),
            _ => {
                assert_eq!(action, Action::Install);
                InstallResult::Verified(availability(app, State::Current), false)
            }
        }
    }
}
fn queue(mode: Mode) -> Queue {
    Queue::new(
        &[
            "Bandisoft.Bandizip",
            "Git.Git",
            "procexp",
            "Valve.Steam",
            "autoruns",
            "Bandisoft.Bandizip",
        ]
        .map(str::to_string),
        mode,
    )
    .unwrap()
}
#[test]
fn catalog_is_unique_and_closed() {
    assert_eq!(
        CATALOG.iter().map(|a| &a.id).collect::<BTreeSet<_>>().len(),
        CATALOG.len()
    );
    assert_eq!(
        CATALOG
            .iter()
            .filter(|a| a.source == Source::Winget)
            .count(),
        13
    );
    for bad in [
        "--all",
        "Google.Chrome.EXE",
        "google.chrome",
        "https://example.org/a.exe",
        "a; cmd",
        "",
        r"..\file",
    ] {
        assert!(Queue::new(&[bad.to_owned()], Mode::Ensure).is_err());
    }
    assert!(Queue::new(&[], Mode::Ensure).is_err());
}
#[test]
fn exact_once_retry_and_continue_after_failure() {
    use Phase::*;
    let port = Mock::default();
    let mut q = queue(Mode::Ensure);
    let mut events = vec![];
    ready(q.run(&port, || false, |state| events.push(state.done)));
    assert!(events.windows(2).all(|p| p[0] <= p[1]));
    assert_eq!(
        q.jobs.iter().map(|j| j.phase).collect::<Vec<_>>(),
        [Succeeded, Skipped, Failed, Succeeded, Failed]
    );
    assert_eq!(q.retry_ids(), ["procexp", "autoruns"]);
    assert!(q.jobs[3].reboot);
    assert_eq!(q.log.first().unwrap().phase, Checking);
    assert_eq!(
        q.log.iter().filter(|entry| entry.phase.finished()).count(),
        q.done
    );
    assert_eq!(q.log.last().unwrap().id, "autoruns");
    let entries = q.log.len();
    ready(q.run(&port, || false, |_| {}));
    assert_eq!(q.log.len(), entries);
    assert_eq!(port.starts.load(Ordering::Relaxed), 3);
}
#[test]
fn updates_only_never_installs_missing() {
    let mut q = queue(Mode::Updates);
    let port = Mock::default();
    ready(q.run(&port, || false, |_| {}));
    assert_eq!(port.starts.load(Ordering::Relaxed), 1);
    assert_eq!(q.jobs[0].phase, Phase::Skipped);
    assert_eq!(q.jobs[3].phase, Phase::Succeeded);
}
#[test]
fn cancel_after_check_does_not_start_installer() {
    let mut q = queue(Mode::Ensure);
    let port = Mock::default();
    ready(q.run(&port, || port.checks.load(Ordering::Relaxed) > 0, |_| {}));
    assert_eq!(port.starts.load(Ordering::Relaxed), 0);
    assert!(q.jobs.iter().all(|j| j.phase == Phase::Cancelled));
    assert_eq!(q.done, 5);
}
#[test]
fn office_queue_needs_a_verified_registration_and_never_retries_an_unknown_state() {
    struct Office {
        before: State,
        verified: bool,
    }
    impl UtilityPort for Office {
        async fn inspect(&self, app: &App) -> Availability {
            Availability {
                state: self.before,
                ..Availability::unavailable(app, "설치 정보 조회")
            }
        }
        async fn install(
            &self,
            app: &App,
            action: Action,
            before: &Availability,
            _: &mut InstallProgress<'_>,
        ) -> InstallResult {
            assert_eq!(before.state, State::Missing);
            assert_eq!(action, Action::Install);
            if self.verified {
                InstallResult::Verified(
                    Availability {
                        state: State::Installed,
                        installed: Some("0.14.2".into()),
                        ..Availability::unavailable(app, "이음오피스 버전 확인")
                    },
                    false,
                )
            } else {
                InstallResult::Unconfirmed("종료 후 등록 정보 미확인".into())
            }
        }
    }
    for (before, verified, phase) in [
        (State::Unknown, false, Phase::Unconfirmed),
        (State::Missing, false, Phase::Unconfirmed),
        (State::Missing, true, Phase::Succeeded),
    ] {
        let mut queue = Queue::new(&["ieumoffice".into()], Mode::Ensure).unwrap();
        ready(queue.run(&Office { before, verified }, || false, |_| {}));
        assert_eq!(queue.done, 1);
        assert_eq!(queue.jobs[0].phase, phase);
        assert!(queue.retry_ids().is_empty());
        let result = queue.jobs[0].version.as_ref().unwrap();
        assert_eq!(result.id, "ieumoffice");
        assert_eq!(
            result.state,
            if verified {
                State::Installed
            } else {
                State::Unknown
            }
        );
        assert_eq!(result.installed.as_deref(), verified.then_some("0.14.2"));
        assert_eq!(
            queue.log.iter().any(|v| v.phase == Phase::Installing),
            before == State::Missing
        );
    }
}
#[test]
fn cancelling_an_office_download_stops_the_queue_and_does_not_offer_a_retry() {
    let mut q = Queue::new(&["ieumoffice".into(), "procexp".into()], Mode::Ensure).unwrap();
    let port = Mock {
        cancelled_before_launch: true,
        ..Mock::default()
    };
    ready(q.run(&port, || false, |_| {}));
    assert_eq!(port.starts.load(Ordering::Relaxed), 0);
    assert_eq!(port.checks.load(Ordering::Relaxed), 1);
    assert_eq!(q.done, 2);
    assert!(q.stopping && q.jobs.iter().all(|job| job.phase == Phase::Cancelled));
    assert!(q.retry_ids().is_empty());
    assert_eq!(
        q.log.iter().map(|l| l.phase).collect::<Vec<_>>(),
        [
            Phase::Checking,
            Phase::Installing,
            Phase::Cancelled,
            Phase::Cancelled
        ]
    );
}
#[test]
fn installer_timeout_cannot_overlap_next_install() {
    let mut q = queue(Mode::Ensure);
    let port = Mock {
        stall: true,
        ..Mock::default()
    };
    ready(q.run(&port, || false, |_| {}));
    assert_eq!(q.jobs[0].phase, Phase::Unconfirmed);
    let version = q.jobs[0].version.as_ref().unwrap();
    assert_eq!(version.state, State::Unknown);
    assert!(version.installed.is_none());
    assert!(matches!(decide(Mode::Ensure, version), Decision::Fail(_)));
    assert!(q.stopping && q.jobs[1..].iter().all(|j| j.phase == Phase::Cancelled));
    assert_eq!(q.done, 5);
}

#[test]
fn default_sections_are_minimal_and_only_standard_apps_are_in_packs() {
    for id in [
        "Google.Chrome",
        "Google.Chrome.EXE",
        "voidtools.Everything",
        "SumatraPDF.SumatraPDF",
        "Daum.PotPlayer",
        "Mozilla.Firefox",
        "7zip.7zip",
        "Notepad++.Notepad++",
        "Microsoft.PowerToys",
        "VideoLAN.VLC",
        "Microsoft.VCRedist.2015+.x64",
        "Microsoft.VCRedist.2015+.x86",
        "Microsoft.VisualStudioCode",
        "Microsoft.OneDrive",
        "rufus",
        "EpicGames.EpicGamesLauncher",
        "Microsoft.DirectX",
        "Nvidia.NvidiaApp",
        "Adobe.Acrobat.Reader.64-bit",
    ] {
        assert!(lookup(id).is_none(), "{id}");
        assert!(Queue::new(&[id.into()], Mode::Ensure).is_err());
    }
    let ids = |section| {
        CATALOG
            .iter()
            .filter(|a| a.section == section)
            .map(|a| a.id.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(Section::Standard).len(), 12);
    assert_eq!(ids(Section::Office), ["ieumoffice"]);
    assert_eq!(
        ids(Section::Expert),
        ["procexp", "autoruns", "OBSProject.OBSStudio"]
    );
    assert_eq!(CATALOG.len(), 16);
    let obs = lookup("OBSProject.OBSStudio").unwrap();
    assert_eq!(obs.source, Source::Winget);
    assert!(obs.exclude_from_select_all && obs.packs.is_empty());
    assert_eq!(CATALOG.iter().filter(|a| a.name == "OBS Studio").count(), 1);
    assert!(CATALOG.iter().all(|a| !a.name.contains("Acrobat")));
    let merged = CATALOG
        .merged(br#"[{"id":"obsproject.obsstudio","name":"Repeat"},{"id":"naver.whale","name":"Duplicate"}]"#)
        .unwrap();
    assert_eq!(merged.len(), CATALOG.len());
    assert_eq!(merged.lookup("NAVER.Whale").unwrap().name, "네이버 웨일");
}

#[test]
fn two_presets_have_exact_members_in_grid_order_and_leave_individual_apps_out() {
    let essentials = [
        "Bandisoft.Bandizip",
        "Kakao.KakaoTalk",
        "Bandisoft.BandiView",
        "NAVER.Whale",
        "Discord.Discord",
        "Valve.Steam",
    ];
    let checks = [
        "CPUID.CPU-Z",
        "TechPowerUp.GPU-Z",
        "REALiX.HWiNFO",
        "CrystalDewWorld.CrystalDiskInfo",
        "CrystalDewWorld.CrystalDiskMark",
    ];
    let expected = essentials
        .iter()
        .chain(&checks)
        .copied()
        .collect::<Vec<_>>();
    let grid = CATALOG
        .iter()
        .filter(|a| a.section == Section::Standard)
        .map(|a| a.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(&grid[..expected.len()], expected);
    assert_eq!(grid.last(), Some(&"Git.Git"));
    for app in CATALOG.iter() {
        let packs: &[&str] = if essentials.contains(&app.id.as_str()) {
            &["기본"]
        } else if checks.contains(&app.id.as_str()) {
            &["점검"]
        } else {
            &[]
        };
        assert_eq!(app.packs, packs, "{}", app.id);
        assert_eq!(app.exclude_from_select_all, packs.is_empty(), "{}", app.id);
    }
    let whale = lookup("NAVER.Whale").unwrap();
    assert_eq!(whale.source, Source::Winget);
    assert_eq!(whale.description, "웹 브라우저");
    let queue = Queue::new(&essentials.map(String::from), Mode::Ensure).unwrap();
    assert_eq!(
        queue.jobs.iter().map(|j| j.id.as_str()).collect::<Vec<_>>(),
        essentials
    );
}

#[test]
fn merge_keeps_builtin_identity_and_uses_one_catalog_through_queue_and_retry() {
    let input = r#"{"apps":[{"id":"git.git","name":"Fake"},{"id":"procexp","name":"Fake"},
        {"id":"Example.Editor","name":"Editor","category":"문서","description":"추가 편집기","source":"winget"},
        {"id":"example.editor","name":"Duplicate"}]}"#;
    let cat = CATALOG.merged(input.as_bytes()).unwrap();
    assert_eq!(cat.len(), CATALOG.len() + 1);
    assert_eq!(cat.lookup("Git.Git").unwrap().name, "Git");
    assert_eq!(cat.lookup("procexp").unwrap().source, Source::Direct);
    let row = cat.lookup("Example.Editor").unwrap();
    assert_eq!(row.section, Section::Custom);
    assert_eq!(row.source, Source::Winget);
    assert!(row.packs.is_empty());
    let ids = ["Example.Editor", "procexp", "Example.Editor", "ieumoffice"].map(str::to_owned);
    assert!(Queue::new(&ids, Mode::Ensure).is_err());
    let mut q = Queue::in_catalog(&cat, &ids, Mode::Ensure).unwrap();
    drop(cat);
    let port = Mock::default();
    ready(q.run(&port, || false, |_| {}));
    assert_eq!(q.done, 3);
    assert_eq!(q.retry_ids(), ["procexp"]);
    assert_eq!(q.jobs[2].id, "ieumoffice");
    assert!(serde_json::to_value(&q).unwrap().get("catalog").is_none());
    let extra = CATALOG
        .merged(b"\xef\xbb\xbf[{\"wingetId\":\"Microsoft.VCRedist.2015+.x64\"}]")
        .unwrap();
    assert_eq!(extra.len(), CATALOG.len() + 1);
}

#[test]
fn custom_catalog_rejects_injected_commands_ambiguous_labels_and_oversized_files() {
    for id in [
        "--force",
        "D:/abc.exe",
        "a.exe --force",
        "abc..abc",
        "https://a.b",
        ".a",
        "a.-b",
        "a.b\n",
        "a\\b.x",
    ] {
        let input = serde_json::json!([{"id":id}]);
        assert!(
            CATALOG.merged(input.to_string().as_bytes()).is_err(),
            "{id}"
        );
    }
    for json in [
        r#"[{"id":"Example.App","source":"direct"}]"#,
        r#"[{"id":"Example.App","args":"--all"}]"#,
        r#"[{"id":"Example.App","url":"https://example.com"}]"#,
        r#"[{"id":"Example.App","packs":["default"]}]"#,
        r#"[{"id":"Example.App","name":"Git"}]"#,
        r#"[{"id":"Example.App","name":"A\u202eB"}]"#,
        r#"{"unexpected": true, "apps":[]}"#,
        "invalid",
    ] {
        assert!(CATALOG.merged(json.as_bytes()).is_err(), "{json}");
    }
    assert!(CATALOG.merged(&vec![b' '; 131073]).is_err());
    let many = vec![serde_json::json!({"id":"Example.Id"}); 65];
    assert!(CATALOG.merged(&serde_json::to_vec(&many).unwrap()).is_err());
}
