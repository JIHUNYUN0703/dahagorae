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
            return InstallResult::TimedOut(InstallerReceipt::default());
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
        12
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
        [Succeeded, Skipped, Failed, Succeeded, LookupError]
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
fn missing_at_execution_skips_the_bandizip_retry_and_only_installs_manual_kakao() {
    const ZIP: &str = "Bandisoft.Bandizip";
    const KAKAO: &str = "Kakao.KakaoTalk";
    struct FailedUpdate;
    impl UtilityPort for FailedUpdate {
        async fn inspect(&self, app: &App) -> Availability {
            availability(app, State::Update)
        }
        async fn install(
            &self,
            app: &App,
            action: Action,
            _: &Availability,
            _: &mut InstallProgress<'_>,
        ) -> InstallResult {
            assert_eq!((app.id.as_str(), action), (ZIP, Action::Upgrade));
            InstallResult::Failed("업데이트 실패".into())
        }
    }

    let mut first = Queue::new(&[ZIP.into()], Mode::Updates).unwrap();
    ready(first.run(&FailedUpdate, || false, |_| {}));
    assert_eq!(first.retry_ids(), [ZIP]);
    let id = first.batch_id;
    let mut retry = Queue::new(&[ZIP.into()], Mode::Updates)
        .unwrap()
        .following(Some(&mut first), Some(id))
        .unwrap();
    let missing = Mock::default();
    let zip = availability(lookup(ZIP).unwrap(), State::Missing);
    assert!(matches!(decide(retry.mode, &zip), Decision::Skip(_)));
    ready(retry.run(&missing, || false, |_| {}));
    assert_eq!(retry.jobs[0].phase, Phase::Skipped);
    assert_eq!(
        retry.jobs[0].version.as_ref().unwrap().state,
        State::Missing
    );
    assert!(retry.jobs[0].message.contains("업데이트에서 제외"));
    assert!(retry.log.iter().any(|e| e.message == "업데이트 실패"));
    assert_eq!(missing.starts.load(Ordering::Relaxed), 0);

    let mut manual = Queue::new(&[KAKAO.into()], Mode::Ensure)
        .unwrap()
        .following(Some(&mut retry), None)
        .unwrap();
    let kakao = availability(lookup(KAKAO).unwrap(), State::Missing);
    assert_eq!(decide(manual.mode, &kakao), Decision::Run(Action::Install));
    ready(manual.run(&missing, || false, |_| {}));
    assert_eq!(manual.jobs[0].id, KAKAO);
    assert_eq!(manual.jobs[0].phase, Phase::Succeeded);
    assert_eq!(missing.checks.load(Ordering::Relaxed), 2);
    assert_eq!(missing.starts.load(Ordering::Relaxed), 1);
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
    assert_eq!(q.jobs[0].phase, Phase::TimedOut);
    assert!(q.jobs[0].message.contains("30분"));
    assert!(q.jobs[0].message.contains("설치 창"));
    assert_eq!(port.starts.load(Ordering::Relaxed), 1);
    assert_eq!(port.checks.load(Ordering::Relaxed), 1);
    let version = q.jobs[0].version.as_ref().unwrap();
    assert_eq!(version.state, State::Unknown);
    assert!(version.installed.is_none());
    assert!(matches!(decide(Mode::Ensure, version), Decision::Fail(_)));
    assert!(q.stopping && q.jobs[1..].iter().all(|j| j.phase == Phase::Stopped));
    assert!(q.retry_ids().is_empty());
    assert_eq!(q.done, 5);
}

struct Simulate<F>(F);
impl<F: Fn(&App) -> InstallResult + Sync> UtilityPort for Simulate<F> {
    async fn inspect(&self, app: &App) -> Availability {
        availability(app, State::Missing)
    }
    async fn install(
        &self,
        app: &App,
        _: Action,
        _: &Availability,
        _: &mut InstallProgress<'_>,
    ) -> InstallResult {
        (self.0)(app)
    }
}

fn simulate(q: &mut Queue, install: impl Fn(&App) -> InstallResult + Sync) {
    let mut last_revision = None;
    ready(q.run(
        &Simulate(install),
        || false,
        |event| {
            assert!(last_revision.is_none_or(|r| event.revision > r));
            last_revision = Some(event.revision);
        },
    ));
    assert_eq!(q.done, q.jobs.len());
}

#[test]
fn six_apps_retry_only_one_keeps_five_successes_their_reboot_and_the_original_error() {
    let ids: Vec<_> = CATALOG
        .iter()
        .filter(|a| a.packs.contains(&"기본") || a.id == "CPUID.CPU-Z")
        .map(|a| a.id.clone())
        .collect();
    let mut initial = Queue::new(&ids, Mode::Ensure).unwrap();
    let failed = "Bandisoft.Bandizip";
    simulate(&mut initial, |app| {
        if app.id == failed {
            InstallResult::ManualDownload("종료 코드 0x8A150011\nSHA-256 불일치".into())
        } else {
            InstallResult::Verified(availability(app, State::Current), app.id == "Valve.Steam")
        }
    });
    assert_eq!(
        initial
            .jobs
            .iter()
            .filter(|j| j.phase == Phase::Succeeded)
            .count(),
        5
    );
    assert_eq!(initial.retry_ids(), [failed]);
    assert!(initial.reboot_required);
    let batch = initial.batch_id;
    let mut retry = Queue::new(&initial.retry_ids(), initial.mode)
        .unwrap()
        .following(Some(&mut initial), Some(batch))
        .unwrap();
    assert_eq!(retry.done, 5);
    assert!(retry.reboot_required && retry.revision > initial.revision);
    assert_eq!(retry.batch_id, initial.batch_id);
    assert_eq!(
        retry
            .jobs
            .iter()
            .filter(|j| j.phase == Phase::Queued)
            .count(),
        1
    );
    simulate(&mut retry, |app| {
        assert_eq!(app.id, failed);
        InstallResult::Verified(availability(app, State::Current), false)
    });
    assert_eq!((retry.jobs.len(), retry.done, retry.retries), (6, 6, 1));
    assert!(
        retry
            .jobs
            .iter()
            .all(|j| j.phase == Phase::Succeeded && !j.manual_download)
    );
    assert_eq!(retry.jobs.iter().filter(|j| j.reboot).count(), 1);
    assert!(retry.reboot_required);
    assert!(retry.retry_ids().is_empty());
    let attempts: Vec<_> = retry
        .log
        .iter()
        .filter(|e| e.id == failed && e.phase.finished())
        .collect();
    assert_eq!(attempts.len(), 2);
    assert_eq!((attempts[0].attempt, attempts[0].phase), (1, Phase::Failed));
    assert!(attempts[0].manual_download && attempts[0].message.contains("0x8A150011"));
    assert_eq!(
        (attempts[1].attempt, attempts[1].phase),
        (2, Phase::Succeeded)
    );
    assert_eq!(
        retry
            .log
            .iter()
            .filter(|e| e.phase == Phase::Succeeded)
            .count(),
        6
    );
    let other = Queue::new(&["Git.Git".into()], Mode::Ensure)
        .unwrap()
        .following(Some(&mut retry), None)
        .unwrap();
    assert!(other.reboot_required && other.batch_id > retry.batch_id);
    assert_eq!(
        (other.retries, other.jobs.len(), other.log.len()),
        (0, 1, 0)
    );
}

#[test]
fn retry_requires_current_failed_set_and_mode_and_never_counts_an_app_twice() {
    let ids = ["Valve.Steam", "Kakao.KakaoTalk"].map(str::to_owned);
    let mut q = Queue::new(&ids, Mode::Ensure).unwrap();
    let next = |mode| Queue::new(&ids[..1], mode).unwrap();
    assert!(next(Mode::Ensure).following(None, Some(1)).is_err());
    assert!(next(Mode::Ensure).following(Some(&mut q), None).is_err());
    simulate(&mut q, |app| {
        if app.id == ids[0] {
            InstallResult::Denied("관리자 승인 취소".into())
        } else {
            InstallResult::Verified(availability(app, State::Current), false)
        }
    });
    assert_eq!(q.jobs[0].phase, Phase::Denied);
    assert_eq!(q.jobs[1].phase, Phase::Succeeded);
    assert_eq!(q.retry_ids(), ids[..1]);
    assert!(
        Queue::new(&ids, Mode::Ensure)
            .unwrap()
            .following(Some(&mut q), Some(1))
            .is_err()
    );
    assert!(
        next(Mode::Updates)
            .following(Some(&mut q), Some(1))
            .is_err()
    );
    assert!(next(Mode::Ensure).following(Some(&mut q), Some(2)).is_err());
    for attempt in 2..=4 {
        q = next(Mode::Ensure).following(Some(&mut q), Some(1)).unwrap();
        assert_eq!(
            (q.jobs[0].attempt, q.jobs[1].attempt, q.done),
            (attempt, 1, 1)
        );
        simulate(&mut q, |app| {
            assert_eq!(app.id, ids[0]);
            if attempt == 4 {
                InstallResult::Verified(availability(app, State::Current), false)
            } else {
                InstallResult::Failed(format!("오류 {attempt}"))
            }
        });
    }
    assert_eq!((q.retries, q.done, q.jobs.len()), (3, 2, 2));
    assert_eq!(
        q.log.iter().filter(|e| e.phase == Phase::Succeeded).count(),
        2
    );
    assert!(
        !q.log
            .iter()
            .any(|entry| entry.id == ids[1] && entry.attempt != 1)
    );
    assert!(next(Mode::Ensure).following(Some(&mut q), Some(1)).is_err());
}

#[test]
fn last_app_timeout_is_not_a_cancellation_and_needs_a_conclusive_fresh_scan() {
    let ids = ["Valve.Steam", "Kakao.KakaoTalk"].map(str::to_owned);
    let mut q = Queue::new(&ids, Mode::Ensure).unwrap();
    simulate(&mut q, |app| {
        if app.id == ids[0] {
            InstallResult::Verified(availability(app, State::Current), false)
        } else {
            InstallResult::TimedOut(InstallerReceipt::default())
        }
    });
    assert_eq!(
        (q.jobs[0].phase, q.jobs[1].phase),
        (Phase::Succeeded, Phase::TimedOut)
    );
    assert_eq!(
        serde_json::to_value(&q).unwrap()["jobs"][1]["phase"],
        "timedOut"
    );
    assert!(q.retry_ids().is_empty());
    let resubmit = |q: &mut Queue| {
        Queue::new(&ids[1..], Mode::Ensure)
            .unwrap()
            .following(Some(q), None)
    };
    assert!(resubmit(&mut q).is_err());
    let mut other = Queue::new(&ids[..1], Mode::Ensure)
        .unwrap()
        .following(Some(&mut q), None)
        .unwrap();
    simulate(&mut other, |app| {
        InstallResult::Verified(availability(app, State::Current), false)
    });
    let revision = other.revision;
    for state in [State::Unknown, State::Unavailable] {
        other.rechecked(&availability(lookup(&ids[1]).unwrap(), state));
        assert!(resubmit(&mut other).is_err());
        assert_eq!(other.revision, revision);
    }
    other.rechecked(&availability(lookup(&ids[1]).unwrap(), State::Missing));
    assert!(resubmit(&mut other).is_err());
    other.rechecked(&availability(lookup(&ids[1]).unwrap(), State::Update));
    assert!(resubmit(&mut other).is_err());
    other.rechecked(&availability(lookup(&ids[1]).unwrap(), State::Current));
    assert!(resubmit(&mut other).is_ok());
    assert_eq!(other.revision, revision + 1);
    assert_eq!(q.jobs[1].phase, Phase::TimedOut);
}

#[test]
fn late_exit_is_bound_to_the_timed_out_job_and_keeps_reboot_across_scans_and_batches() {
    for (id, code, next_batch) in [
        ("Valve.Steam", 0x8a150109, false),
        ("ieumoffice", 3010, true),
        ("Bandisoft.Bandizip", 3010, false),
    ] {
        let app = lookup(id).unwrap();
        let request = || Queue::new(&[id.into()], Mode::Ensure).unwrap();
        let mut q = request();
        let receipt = InstallerReceipt::default();
        simulate(&mut q, |_| InstallResult::TimedOut(receipt.clone()));
        let initial_revision = q.revision;
        q.collect_late_exits();
        assert_eq!(q.revision, initial_revision);
        assert!(!q.reboot_required);
        assert!(q.blocked_ids.contains(id));
        assert!(
            serde_json::to_value(&q).unwrap()["jobs"][0]
                .get("receipt")
                .is_none()
        );

        receipt.record(code, true);
        receipt.record(0, false);
        let next = if next_batch {
            Some(
                Queue::new(&["Git.Git".into()], Mode::Ensure)
                    .unwrap()
                    .following(Some(&mut q), None)
                    .unwrap(),
            )
        } else {
            q.rechecked(&availability(app, State::Missing));
            None
        };
        assert_eq!(q.revision, initial_revision + 1);
        assert!(q.reboot_required && q.jobs[0].reboot);
        assert_eq!(q.jobs[0].phase, Phase::TimedOut);
        assert_eq!(q.jobs[0].version.as_ref().unwrap().state, State::Unknown);
        assert!(q.retry_ids().is_empty());
        q.collect_late_exits();
        assert_eq!(q.revision, initial_revision + 1);
        let log = &q.log.last().unwrap().message;
        assert!(log.contains("30분") && log.contains("재부팅"));
        assert_eq!(log.matches(&format!("0x{code:08X}")).count(), 1);

        let mut current = next.unwrap_or(q);
        if next_batch {
            simulate(&mut current, |a| {
                InstallResult::Verified(availability(a, State::Current), false)
            });
        }
        for state in [
            State::Missing,
            State::Update,
            State::Unknown,
            State::Unavailable,
        ] {
            current.rechecked(&availability(app, state));
            assert!(current.reboot_required && current.blocked_ids.contains(id));
            let reason = request().following(Some(&mut current), None).unwrap_err();
            assert!(reason.contains("재부팅"));
        }
        current.rechecked(&availability(app, State::Current));
        assert!(current.reboot_required && !current.blocked_ids.contains(id));
    }
}

#[test]
fn installer_cancellation_unverified_registration_and_unknown_exit_remain_distinct() {
    let ids = [
        "Valve.Steam",
        "Kakao.KakaoTalk",
        "Git.Git",
        "OBSProject.OBSStudio",
    ]
    .map(str::to_owned);
    let mut q = Queue::new(&ids, Mode::Ensure).unwrap();
    simulate(&mut q, |app| match app.id.as_str() {
        "Valve.Steam" => InstallResult::Dismissed("설치 취소".into()),
        "Kakao.KakaoTalk" => InstallResult::Unconfirmed("버전 미확인".into()),
        "Git.Git" => InstallResult::Stop("종료 미확인".into()),
        _ => panic!("실행되지 않아야 할 설치"),
    });
    assert_eq!(
        q.jobs.iter().map(|j| j.phase).collect::<Vec<_>>(),
        [
            Phase::Cancelled,
            Phase::Unconfirmed,
            Phase::Unconfirmed,
            Phase::Stopped
        ]
    );
    assert_eq!(
        q.blocked_ids,
        BTreeSet::from([ids[1].clone(), ids[2].clone()])
    );
    assert!(q.retry_ids().is_empty());
}

#[test]
fn reboot_signal_is_not_proof_of_installation() {
    let ids = ["Valve.Steam", "Kakao.KakaoTalk"].map(str::to_owned);
    for (restart, first, second) in [
        (
            Restart::PendingVerification,
            Phase::Unconfirmed,
            Phase::Succeeded,
        ),
        (Restart::BeforeInstall, Phase::Failed, Phase::Succeeded),
        (Restart::Initiated, Phase::Unconfirmed, Phase::Stopped),
    ] {
        let mut q = Queue::new(&ids, Mode::Ensure).unwrap();
        simulate(&mut q, |app| {
            if app.id == ids[0] {
                InstallResult::Reboot(restart, "재부팅 필요".into())
            } else {
                InstallResult::Verified(availability(app, State::Current), false)
            }
        });
        assert!(q.reboot_required && q.jobs[0].reboot);
        assert_eq!((q.jobs[0].phase, q.jobs[1].phase), (first, second));
        if first == Phase::Unconfirmed {
            let app = lookup(&ids[0]).unwrap();
            let mut next = Queue::new(&ids[1..], Mode::Ensure)
                .unwrap()
                .following(Some(&mut q), None)
                .unwrap();
            for state in [State::Missing, State::Update] {
                next.rechecked(&availability(app, state));
                assert!(next.blocked_ids.contains(&app.id));
            }
            next.rechecked(&availability(app, State::Current));
            assert!(next.blocked_ids.is_empty());
            assert!(next.reboot_required);
        }
    }
}

#[test]
fn before_install_reboot_blocks_immediate_retry_without_blocking_other_retries() {
    let steam = "Valve.Steam".to_owned();
    let kakao = "Kakao.KakaoTalk".to_owned();
    let mut single = Queue::new(std::slice::from_ref(&steam), Mode::Ensure).unwrap();
    simulate(&mut single, |_| {
        InstallResult::Reboot(
            Restart::BeforeInstall,
            "Windows를 다시 시작한 뒤 설치하세요.".into(),
        )
    });
    assert!(single.reboot_required && single.jobs[0].reboot);
    assert_eq!(single.jobs[0].phase, Phase::Failed);
    assert!(single.blocked_ids.contains(&steam));
    assert!(single.retry_ids().is_empty());
    let batch = single.batch_id;
    assert!(
        Queue::new(std::slice::from_ref(&steam), Mode::Ensure)
            .unwrap()
            .following(Some(&mut single), Some(batch))
            .is_err()
    );
    let reason = Queue::new(std::slice::from_ref(&steam), Mode::Ensure)
        .unwrap()
        .following(Some(&mut single), None)
        .unwrap_err();
    assert!(reason.contains("재부팅"));
    let app = lookup(&steam).unwrap();
    for state in [State::Missing, State::Update, State::Unknown] {
        single.rechecked(&availability(app, state));
        assert!(single.blocked_ids.contains(&steam));
    }
    single.rechecked(&availability(app, State::Current));
    assert!(!single.blocked_ids.contains(&steam) && single.reboot_required);

    // A non-reboot failure in the same batch remains retryable while the reboot-blocked app stays locked.
    let ids = [steam.clone(), kakao.clone()];
    let mut mixed = Queue::new(&ids, Mode::Ensure).unwrap();
    simulate(&mut mixed, |a| {
        if a.id == steam {
            InstallResult::Reboot(
                Restart::BeforeInstall,
                "Windows를 다시 시작한 뒤 설치하세요.".into(),
            )
        } else {
            InstallResult::Failed("네트워크 오류".into())
        }
    });
    assert_eq!(mixed.retry_ids(), [kakao.as_str()]);
    assert!(mixed.blocked_ids.contains(&steam) && !mixed.blocked_ids.contains(&kakao));
    let batch = mixed.batch_id;
    let mut retry = Queue::new(std::slice::from_ref(&kakao), Mode::Ensure)
        .unwrap()
        .following(Some(&mut mixed), Some(batch))
        .unwrap();
    simulate(&mut retry, |a| {
        assert_eq!(a.id, kakao);
        InstallResult::Verified(availability(a, State::Current), false)
    });
    assert_eq!(
        (retry.jobs[0].phase, retry.jobs[1].phase),
        (Phase::Failed, Phase::Succeeded)
    );
    assert!(retry.jobs[0].reboot && retry.reboot_required);
    assert!(retry.blocked_ids.contains(&steam));
    assert!(retry.retry_ids().is_empty());
}

#[test]
fn retired_bandiview_cannot_enter_a_builtin_install_or_update_batch() {
    let retired = "Bandisoft.BandiView";
    for mode in [Mode::Ensure, Mode::Updates] {
        assert!(Queue::new(&[retired.into()], mode).is_err());
        assert!(Queue::new(&["Bandisoft.Bandizip".into(), retired.into()], mode).is_err());
        assert!(Queue::new(&["Bandisoft.Bandizip".into()], mode).is_ok());
    }
    assert!(lookup(retired).is_none());
    assert!(CATALOG.iter().all(|app| app.name != "반디뷰"));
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
        "REALiX.HWiNFO",
        "CPUID.HWMonitorPro",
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
    assert_eq!(ids(Section::Standard).len(), 11);
    assert_eq!(ids(Section::Office), ["ieumoffice"]);
    assert_eq!(
        ids(Section::Expert),
        ["procexp", "autoruns", "OBSProject.OBSStudio"]
    );
    assert_eq!(CATALOG.len(), 15);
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
        "NAVER.Whale",
        "Discord.Discord",
        "Valve.Steam",
    ];
    let checks = [
        "CPUID.CPU-Z",
        "TechPowerUp.GPU-Z",
        "CPUID.HWMonitor",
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
fn hwmonitor_free_is_the_only_monitor_in_the_builtin_inspection_queue() {
    let id = "CPUID.HWMonitor";
    let monitor = lookup(id).unwrap();
    assert_eq!(monitor.name, "HWMonitor Free");
    assert_eq!(monitor.source, Source::Winget);
    assert_eq!(monitor.packs, ["점검"]);
    assert_eq!(monitor.alternate, None);
    assert_eq!(CATALOG.iter().filter(|a| a.id.starts_with(id)).count(), 1);
    for mode in [Mode::Ensure, Mode::Updates] {
        let queue = Queue::new(&[id.into()], mode).unwrap();
        assert_eq!(queue.mode, mode);
        assert_eq!(queue.jobs[0].id, id);
        for retired in ["REALiX.HWiNFO", "CPUID.HWMonitorPro"] {
            assert!(Queue::new(&[retired.into()], mode).is_err());
        }
    }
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
