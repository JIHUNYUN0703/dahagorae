//! Run the real install and recovery flow with only the OS boundaries replaced.
use super::*;
use dahagorae_core::{
    settings::Value,
    utility::{CATALOG, Catalog, Decision, Mode, decide},
};
use std::sync::Mutex;

const ZIP: &str = "Bandisoft.Bandizip";

#[derive(Debug)]
pub(super) struct Fixture {
    dir: PathBuf,
    package: String,
    code: u32,
    after: &'static str,
    stale: bool,
    events: Mutex<Vec<String>>,
}

impl Fixture {
    fn entries(&self) -> serde_json::Value {
        let mut journal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(self.dir.join("pending.json")).unwrap()).unwrap();
        journal["entries"].take()
    }

    fn record(&self, event: &str) -> bool {
        let mut events = self.events.lock().unwrap();
        let upgraded = events.iter().any(|s| s == "upgrade");
        events.push(event.into());
        upgraded
    }

    pub(super) fn output(&self, args: &[&str]) -> Output {
        let after = self.record(args[0]);
        let mut code = 0;
        let stdout = if args[0] == "source" {
            assert_eq!(args[1], "export");
            r#"{"Name":"winget","Type":"Microsoft.PreIndexed.Package","Arg":"https://cdn.winget.microsoft.com/cache","Identifier":"Microsoft.Winget.Source_8wekyb3d8bbwe"}"#.to_owned()
        } else {
            let id = args[2];
            assert_eq!(&args[1..6], &["--id", id, "--exact", "--source", "winget"]);
            // Only the independent catalog rescan may start at the primary ID again.
            if after && !self.events.lock().unwrap().iter().any(|s| s == "rescan") {
                assert_eq!(id, self.package, "post-install lookup switched package");
            }
            let latest = if after { self.after } else { "8.03" };
            match args[0] {
                "show" => format!("Test [{id}]\nVersion\n-------\n{latest}"),
                "list" if id != self.package => {
                    code = NOT_FOUND;
                    String::new()
                }
                "list" if after => format!("Test {id} {latest} winget"),
                "list" => format!("Test {id} 8.02 {latest} winget"),
                _ => panic!("unexpected WinGet query: {args:?}"),
            }
        };
        Output {
            code,
            stdout,
            stderr: String::new(),
        }
    }

    pub(super) fn registration(&self, app: &App) -> Result<Option<Registration>, &'static str> {
        assert!(registered_name(app, "Bandizip"));
        let after = self.record("registration");
        let location = if after && self.stale {
            self.dir.join("absent")
        } else {
            self.dir.clone()
        };
        Registration::read(|field| match field {
            "DisplayVersion" => Value::text(if after { self.after } else { "8.02" }),
            "InstallLocation" => Value::text(location.display().to_string()),
            _ => Value::missing(),
        })
        .map(Some)
    }

    pub(super) fn install(&self, cmd: &Command) -> Output {
        let args: Vec<_> = cmd
            .as_std()
            .get_args()
            .map(|a| a.to_str().unwrap())
            .collect();
        assert_eq!(
            &args[..6],
            &[
                "upgrade",
                "--id",
                self.package.as_str(),
                "--exact",
                "--source",
                "winget"
            ]
        );
        assert_eq!(args, install_args(&self.package, Action::Upgrade));
        assert!(!self.record("upgrade"), "duplicate dispatch");
        let entries = self.entries();
        assert_eq!(entries[0]["before"], "8.02");
        assert_eq!(entries[0]["target"], "8.03");
        Output {
            code: self.code,
            stdout: String::new(),
            stderr: String::new(),
        }
    }
}

async fn upgrade(
    catalog: &Catalog,
    id: &str,
    code: u32,
    after: &'static str,
    stale: bool,
) -> (InstallResult, bool, Vec<String>) {
    let _serial = crate::utilities::INSTALLER_TEST.lock().await;
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let app = catalog.lookup(id).unwrap();
    let fixture = Arc::new(Fixture {
        dir: dir.into(),
        package: app.alternate.unwrap_or(id).into(),
        code,
        after,
        stale,
        events: Mutex::default(),
    });
    let cli = Winget {
        exe: dir.join("does-not-exist.exe"),
        cwd: dir.into(),
        fixture: Some(fixture.clone()),
    };
    let before = cli.inspect(app).await.unwrap();
    assert_eq!(before.package.as_ref(), Some(&fixture.package));
    assert_eq!(
        decide(Mode::Updates, &before),
        Decision::Run(Action::Upgrade)
    );
    let store = crate::recovery::test_store(dir);
    let mut progress = |_: String| {};
    let result = store
        .protect(app, Action::Upgrade, &before, |ticket| {
            cli.install(
                app,
                Action::Upgrade,
                &before,
                Arc::default(),
                &mut progress,
                ticket,
            )
        })
        .await;
    let events = fixture.events.lock().unwrap().clone();
    // A rescan must not mask premature journal removal or a leftover hold.
    let on_exit = fixture.entries();
    fixture.record("rescan");
    let scan = cli.inspect(app).await.unwrap();
    assert_eq!(
        scan.state,
        if stale {
            State::Unknown
        } else {
            State::Current
        }
    );
    let reopened = crate::recovery::test_store(dir);
    let report = reopened.review(catalog, std::slice::from_ref(&scan));
    assert!(report.error.is_none());
    let blocked = report.blocked(id);
    assert_eq!(on_exit.as_array().unwrap().len(), usize::from(blocked));
    assert_eq!(fixture.entries(), on_exit);
    eprintln!(
        "code=0x{code:08X} after={after} scan={:?} result={result:?} hold={blocked} events={events:?}",
        scan.state
    );
    if blocked {
        assert_eq!(on_exit[0]["id"], id);
        assert_eq!(on_exit[0]["target"], "8.03");
        assert_eq!(on_exit[0]["stage"], "exited");
        assert_eq!(report.items[0].reboot, code == 3010);
        assert!(reopened.begin(app, Action::Upgrade, &before).is_err());
    }
    (result, blocked, events)
}

#[tokio::test]
async fn second_audit_missing_folder_after_exit_keeps_the_hold() {
    let (result, blocked, events) = upgrade(&CATALOG, ZIP, 0, "8.03", true).await;
    assert!(
        matches!(result, InstallResult::Unconfirmed(ref message) if message.contains("설치 폴더"))
    );
    assert!(blocked);
    assert_eq!(
        events,
        [
            "show",
            "list",
            "registration",
            "source",
            "upgrade",
            "show",
            "list",
            "registration",
        ]
    );
}

#[tokio::test]
async fn second_audit_stale_registration_also_blocks_no_op_and_reboot_exits() {
    for code in [NOT_APPLICABLE, ALREADY_INSTALLED, 3010] {
        let (result, blocked, _) = upgrade(&CATALOG, ZIP, code, "8.03", true).await;
        assert!(blocked, "{result:?}");
        if code == 3010 {
            assert!(matches!(
                result,
                InstallResult::Reboot(dahagorae_core::utility::Restart::PendingVerification, _)
            ));
        } else {
            assert!(matches!(result, InstallResult::Unconfirmed(_)));
        }
    }
}

#[tokio::test]
async fn second_audit_exit_rechecks_the_exact_alternate_id_only() {
    let catalog = CATALOG
        .merged(br#"[{"id":"Google.Chrome","name":"Google Chrome"}]"#)
        .unwrap();
    let (result, blocked, events) = upgrade(&catalog, "Google.Chrome", 0, "8.03", false).await;
    assert!(
        matches!(result, InstallResult::Verified(a, false) if a.package.as_deref()==Some("Google.Chrome.EXE"))
    );
    assert!(!blocked);
    assert_eq!(
        events,
        [
            "show", "list", "show", "list", "source", "upgrade", "show", "list"
        ]
    );
}

#[tokio::test]
async fn second_audit_no_op_exit_codes_do_not_clear_an_unreached_target() {
    let mut failures = vec![];
    for code in [NOT_APPLICABLE, ALREADY_INSTALLED, 0] {
        for after in ["8.02", "8.01", "8.02.1"] {
            let (result, blocked, _) = upgrade(&CATALOG, ZIP, code, after, false).await;
            if !matches!(result, InstallResult::Unconfirmed(_)) || !blocked {
                failures.push((code, after, result, blocked));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[tokio::test]
async fn second_audit_confirmed_target_or_higher_preserves_the_exit_kind() {
    for code in [NOT_APPLICABLE, ALREADY_INSTALLED, 0] {
        for after in ["8.03", "8.03.0", "8.04"] {
            let (result, blocked, _) = upgrade(&CATALOG, ZIP, code, after, false).await;
            let status = match result {
                InstallResult::AlreadyCurrent(a) if code != 0 => a,
                InstallResult::Verified(a, false) if code == 0 => a,
                other => panic!("{other:?}"),
            };
            assert_eq!(status.installed.as_deref(), Some(after));
            assert!(!blocked);
        }
    }
}
