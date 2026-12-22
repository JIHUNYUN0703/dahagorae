use super::*;
use std::cell::Cell;

fn before(product: Product, installed: Option<&str>) -> Availability {
    Availability {
        id: product.id.into(),
        package: Some(product.id.into()),
        state: if installed.is_some() {
            State::Update
        } else {
            State::Missing
        },
        installed: installed.map(str::to_owned),
        latest: Some(if product == VIEW { "8.06" } else { "8.02" }.into()),
        note: String::new(),
    }
}

fn record(s: &str) -> Registration {
    Registration {
        version: Some(s.into()),
    }
}

#[test]
fn only_exact_builtin_bandisoft_hash_failures_can_switch_to_the_matching_product() {
    for product in [VIEW, ZIP] {
        let app = lookup(product.id).unwrap();
        assert_eq!(fallback(app, product.id, HASH_MISMATCH), Some(product));
        for code in [
            0, 3010, 0x800704c7, 0x8a150008, 0x8a150014, 0x8a15002b, 0x8a15002d, 0x8a15002e, 1603,
        ] {
            assert_eq!(fallback(app, product.id, code), None, "0x{code:X}");
        }
        let url = reqwest::Url::parse(product.url).unwrap();
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("bandisoft.app"));
        assert_eq!(
            url.path_segments().unwrap().next_back(),
            Some(product.filename)
        );
        assert!(url.query().is_none() && url.fragment().is_none() && url.username().is_empty());
        let mut fake = app.clone();
        fake.section = Section::Custom;
        assert!(fallback(&fake, product.id, HASH_MISMATCH).is_none());
        fake.section = Section::Standard;
        fake.source = Source::Direct;
        assert!(fallback(&fake, product.id, HASH_MISMATCH).is_none());
        assert!(fallback(app, "Bandisoft.BandiView.Beta", HASH_MISMATCH).is_none());
    }
    assert!(fallback(lookup(VIEW.id).unwrap(), ZIP.id, HASH_MISMATCH).is_none());
    for id in ["NAVER.Whale", "Git.Git", "ieumoffice"] {
        assert!(fallback(lookup(id).unwrap(), id, HASH_MISMATCH).is_none());
    }
}

#[test]
fn verifies_signed_product_identity_and_rejects_other_products_and_rollback() {
    let info = |name: &str, version| InstallerInfo {
        company: "Bandisoft".into(),
        description: name.into(),
        version,
    };
    let view = || info("BandiView 8.06 Setup", [8, 6, 0, 0]);
    let zip = || info("Bandizip 8.02 Setup", [8, 2, 0, 0]);
    assert_eq!(VIEW.identity(view(), "8.06").unwrap(), "8.06");
    assert_eq!(ZIP.identity(zip(), "8.2.0.0").unwrap(), "8.02");
    assert!(VIEW.identity(view(), "8.05").is_ok());
    assert!(VIEW.identity(zip(), "8.01").is_err());
    assert!(ZIP.identity(view(), "8.02").is_err());
    assert!(VIEW.identity(view(), "8.07").is_err());
    assert!(VIEW.identity(view(), "unknown").is_err());
    assert!(
        VIEW.identity(info("BandiView 8.07 Setup", [8, 6, 0, 0]), "8.06")
            .is_err()
    );
    assert!(
        VIEW.identity(info("BandiView 8.06 Setup Beta", [8, 6, 0, 0]), "8.06")
            .is_err()
    );
    assert!(
        VIEW.identity(
            InstallerInfo {
                company: "Bandisoft Test".into(),
                ..view()
            },
            "8.06"
        )
        .is_err()
    );
}

#[test]
fn successful_exit_requires_the_expected_registration_for_fresh_install_and_upgrade() {
    for (product, action, old, target, exit) in [
        (VIEW, Action::Install, None, "8.06", 0),
        (ZIP, Action::Upgrade, Some("8.01"), "8.02", 3010),
    ] {
        let baseline = before(product, old);
        let launched = Cell::new(false);
        let result = checked_run(
            &baseline,
            action,
            target,
            &AtomicBool::new(false),
            || {
                Ok(if launched.get() {
                    Some(record(target))
                } else {
                    old.map(record)
                })
            },
            || {
                assert!(!launched.replace(true));
                Ok(exit)
            },
        );
        let InstallResult::Verified(verified, reboot) = result else {
            panic!("{result:?}")
        };
        assert_eq!(verified.id, product.id);
        assert_eq!(verified.installed.as_deref(), Some(target));
        assert_eq!(verified.state, State::Current);
        assert_eq!(reboot, exit == 3010);
    }
    for actual in [None, Some("8.05"), Some("invalid")] {
        let started = Cell::new(false);
        let result = checked_run(
            &before(VIEW, None),
            Action::Install,
            "8.06",
            &AtomicBool::new(false),
            || {
                Ok(if started.get() {
                    actual.map(record)
                } else {
                    None
                })
            },
            || {
                started.set(true);
                Ok(0)
            },
        );
        assert!(matches!(result, InstallResult::Unconfirmed(note) if note.contains("종료 코드 0")));
    }
}

#[test]
fn cancel_registration_races_and_downgrades_do_not_start_an_installer() {
    let never = || panic!("unexpected launch");
    let fresh = before(VIEW, None);
    let install = |observed: Option<&str>, cancel| {
        checked_run(
            &fresh,
            Action::Install,
            "8.06",
            &AtomicBool::new(cancel),
            || Ok(observed.map(record)),
            never,
        )
    };
    assert!(matches!(install(None, true), InstallResult::Cancelled));
    assert!(matches!(
        install(Some("8.06"), false),
        InstallResult::AlreadyCurrent(_)
    ));
    assert!(matches!(
        install(Some("8.05"), false),
        InstallResult::Unconfirmed(_)
    ));
    assert!(matches!(
        checked_run(
            &fresh,
            Action::Install,
            "8.06",
            &AtomicBool::new(false),
            || Err("unreadable"),
            never
        ),
        InstallResult::Unconfirmed(_)
    ));
    for (old, registered) in [
        ("8.01", None),
        ("8.01", Some("8.03")),
        ("8.07", Some("8.07")),
    ] {
        let status = before(VIEW, Some(old));
        let result = checked_run(
            &status,
            Action::Upgrade,
            "8.06",
            &AtomicBool::new(false),
            || Ok(registered.map(record)),
            never,
        );
        assert!(matches!(result, InstallResult::Unconfirmed(_)));
    }
}

#[test]
fn setup_failures_keep_their_own_code_without_triggering_another_recovery() {
    let run = |outcome| {
        checked_run(
            &before(VIEW, None),
            Action::Install,
            "8.06",
            &AtomicBool::new(false),
            || Ok(None),
            || outcome,
        )
    };
    assert!(
        matches!(run(Ok(1603)), InstallResult::Failed(msg) if msg.contains("1603") && msg.contains("0x00000643"))
    );
    assert!(
        matches!(run(Err(LaunchError::Blocked(0x800704c7))), InstallResult::Denied(msg) if msg.contains("UAC") && msg.contains("0x800704C7"))
    );
    assert!(matches!(run(Ok(HASH_MISMATCH)), InstallResult::Failed(_)));
    use dahagorae_core::utility::Restart;
    assert!(
        matches!(run(Ok(1641)), InstallResult::Reboot(Restart::Initiated, msg) if msg.contains("1641"))
    );
    assert!(
        matches!(run(Ok(3010)), InstallResult::Reboot(Restart::PendingVerification, msg) if msg.contains("3010"))
    );
    assert!(matches!(run(Ok(1602)), InstallResult::Dismissed(msg) if msg.contains("1602")));
    assert!(matches!(
        run(Err(LaunchError::Unknown)),
        InstallResult::Stop(_)
    ));
}

#[tokio::test]
#[ignore = "Downloads and verifies both official installers and inspects the shell plan. Never executes either file."]
async fn live_bandisoft_signed_dry_run() {
    let cli = super::super::Winget::connect(false).await.unwrap();
    for product in [VIEW, ZIP] {
        let app = lookup(product.id).unwrap();
        let status = cli.inspect(app).await.unwrap();
        let latest = status.latest.clone().unwrap();
        let body = product.download(&AtomicBool::new(false)).await.unwrap();
        use std::fmt::Write as _;
        let mut hash = String::new();
        for byte in Sha256::digest(&body) {
            write!(hash, "{byte:02X}").unwrap();
        }
        println!("{} {} bytes SHA-256 {hash}", product.url, body.len());
        let path = spawn_blocking(move || {
            let current =
                registry::confirmed_registration(|name| registered_name(app, name)).unwrap();
            println!(
                "Before verification: WinGet {:?}, registered={:?}",
                status.state,
                current.as_ref().and_then(|r| r.version.as_deref())
            );
            if status.state == State::Missing {
                assert!(current.is_none());
            }
            // Use the same signed bytes under the other product's fixed name.
            // Even the correct Bandisoft signature cannot authorize that setup.
            let other = if product == VIEW { ZIP } else { VIEW };
            let cross = other.with_verified(&body, "1.0", |_, _, _| {
                panic!("wrong product reached launch")
            });
            assert_eq!(cross.unwrap_err(), INVALID);
            let partial = product.with_verified(&body[..4096], &latest, |_, _, _| {
                panic!("truncated setup reached launch")
            });
            assert!(partial.is_err());
            println!("Rejected mismatched product and truncated installer");
            product.with_verified(&body, &latest, |setup, path, version| {
                setup.check_plan(path, Some("/S"));
                assert_eq!(path.file_name().unwrap(), product.filename);
                assert!(File::options().write(true).open(path).is_err());
                let file = File::open(path).unwrap();
                assert!(signature::verified_installer(path, &file, "Bandisoft").is_err());
                println!(
                    "Valid · CN/O {SIGNER} · {} {version} · open {} /S · dry run",
                    product.name, product.filename
                );
                path.to_owned()
            })
        })
        .await
        .unwrap()
        .unwrap();
        assert!(!path.exists());
        assert!(!path.parent().unwrap().exists());
        println!("Temporary installer and folder removed");
    }
}
