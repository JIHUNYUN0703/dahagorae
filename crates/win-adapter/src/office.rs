//! One explicitly requested, interactive Windows installer. The release is
//! unsigned, so both filename and the published SHA-256 are pinned at build
//! time. No resolver, custom JSON or IPC parameter can replace the download.
use crate::{
    installer::{self, LaunchError, Options, Setup},
    registry::{Registration, confirmed_registration},
    system::local_path,
    utilities::InstallerGuard,
};
use dahagorae_core::{
    catalog::{OFFICE_FILE, OFFICE_ID, OFFICE_VERSION},
    utility::{Availability, InstallResult, InstallerReceipt, State},
};
use reqwest::{Client, Url, redirect::Policy};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    os::windows::fs::OpenOptionsExt,
    path::Path,
    sync::{
        Arc, LazyLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncWriteExt, BufWriter},
    task::spawn_blocking,
};
use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;

// Keep the single, pinned upstream release separate from publisher metadata.
// The endpoint is built only from compile-time values, never from the catalog or IPC.
static URL: LazyLock<String> = LazyLock::new(|| {
    let host = ["github", "com"].join(".");
    format!("https://{host}/pblsketch/ieumoffice/releases/download/v{OFFICE_VERSION}/{OFFICE_FILE}")
});
const SIZE: u64 = 292_485_126;
const HASH: &str = "f5a19210d58f76b46543219b8f9fdc2943957b79ecd4998a829a297fd6e5a487";
const NETWORK: &str = "이음오피스 공식 릴리스에 연결하지 못했습니다.";
const INTEGRITY: &str = "이음오피스 지정 파일의 크기 또는 SHA-256이 일치하지 않습니다.";
const IO_ERROR: &str = "이음오피스 임시 파일을 저장하거나 읽을 수 없습니다.";
const BLOCKED: &str = "Windows에서 설치를 차단했거나 실행이 취소됐습니다.";
const LOOKUP_FAILED: &str =
    "이음오피스 설치 정보를 조회하지 못했습니다. 전체 버전 확인을 다시 실행하세요.";

fn version(s: &str) -> Option<[u32; 4]> {
    let mut parts = [0; 4];
    let mut iter = s.split('.');
    for (index, num) in parts.iter_mut().enumerate() {
        match iter.next() {
            Some(part) if !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) => {
                *num = part.parse().ok()?
            }
            None if index == 3 => (),
            _ => return None,
        }
    }
    iter.next().is_none().then_some(parts)
}

fn matches_name(s: &str) -> bool {
    let mut words = s.split_whitespace();
    let Some(name) = words.next() else {
        return false;
    };
    (name.eq_ignore_ascii_case("IeumOffice") || name == "이음오피스")
        && words.next().is_none_or(|suffix| version(suffix).is_some())
        && words.next().is_none()
}
fn status(record: Option<Registration>) -> Availability {
    let installed = record.as_ref().and_then(|r| r.version.as_deref());
    let current = installed.and_then(version);
    let (state, note) = if record.is_none() {
        (
            State::Missing,
            "선택 시에만 지정한 Windows 설치 파일을 받습니다.",
        )
    } else if let Some(v) = current {
        if v < version(OFFICE_VERSION).expect("fixed version") {
            (
                State::Update,
                "선택한 경우에만 지정 버전으로 업데이트합니다.",
            )
        } else {
            (
                State::Installed,
                "지정 버전 이상이 설치되어 있습니다. 다시 설치하지 않습니다.",
            )
        }
    } else {
        (
            State::Unknown,
            "설치 버전을 확인할 수 없어 자동 변경에서 제외했습니다.",
        )
    };
    Availability {
        id: OFFICE_ID.into(),
        package: None,
        state,
        installed: installed.filter(|_| current.is_some()).map(str::to_owned),
        latest: None,
        note: note.into(),
    }
}

fn read_status(result: Result<Option<Registration>, &'static str>) -> Availability {
    match result {
        Ok(record) => status(record),
        Err(_) => Availability {
            id: OFFICE_ID.into(),
            package: None,
            state: State::Unknown,
            installed: None,
            latest: None,
            note: LOOKUP_FAILED.into(),
        },
    }
}

pub(crate) fn local_status() -> Availability {
    read_status(confirmed_registration(matches_name))
}
pub(crate) async fn inspect() -> Availability {
    spawn_blocking(local_status)
        .await
        .unwrap_or_else(|_| read_status(Err(LOOKUP_FAILED)))
}

// A process exit is only a signal to query Windows again. A successful
// exit code, an installer file, or another office suite cannot prove installation.
fn after_exit(code: u32, recheck: impl FnOnce() -> Availability) -> InstallResult {
    use InstallResult::*;
    let fresh = recheck();
    let unknown =
        fresh.id != OFFICE_ID || matches!(fresh.state, State::Unknown | State::Unavailable);
    let exit = format!("이음오피스 종료 코드 {code} (0x{code:08X})");
    if !matches!(code, 0 | 3010) {
        let hint =
            installer::advice(code).unwrap_or("설치에 실패했습니다. 설치 창의 안내를 확인하세요.");
        let failure = installer::failure(code, format!("{hint}\n{exit}"));
        return if unknown && matches!(failure, Failed(_)) {
            Unconfirmed(format!("{LOOKUP_FAILED}\n{exit}"))
        } else {
            failure
        };
    }
    if unknown {
        return installer::unverified(format!("{LOOKUP_FAILED}\n{exit}"), code == 3010);
    }
    if fresh.state == State::Installed
        && fresh
            .installed
            .as_deref()
            .and_then(version)
            .is_some_and(|v| v >= version(OFFICE_VERSION).expect("fixed version"))
    {
        return Verified(fresh, code == 3010);
    }
    installer::unverified(
        format!(
            "설치 창 종료 후 이음오피스의 등록 정보와 지정 버전 이상을 확인하지 못했습니다.\n{exit}"
        ),
        code == 3010,
    )
}

fn trusted(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && (url.as_str() == URL.as_str()
            || (url.host_str() == Some("release-assets.githubusercontent.com")
                && url
                    .path()
                    .starts_with("/github-production-release-asset/1416407565/")))
}

fn valid_hash(bytes: u64, hash: Sha256) -> bool {
    use std::fmt::Write;
    let mut digest = String::with_capacity(64);
    for b in hash.finalize() {
        write!(&mut digest, "{b:02x}").unwrap();
    }
    bytes == SIZE && digest == HASH
}

async fn download(cancel: &AtomicBool) -> Result<tempfile::TempDir, &'static str> {
    let client = Client::builder()
        .user_agent("Dahagorae/0.3 (Windows desktop)")
        .https_only(true)
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(600))
        .redirect(Policy::custom(|r| {
            if r.previous().len() < 4 && trusted(r.url()) {
                r.follow()
            } else {
                r.stop()
            }
        }))
        .build()
        .map_err(|_| NETWORK)?;
    let mut response = client.get(URL.as_str()).send().await.map_err(|_| NETWORK)?;
    if response.status() != reqwest::StatusCode::OK || !trusted(response.url()) {
        return Err(NETWORK);
    }
    if response.content_length().is_some_and(|len| len != SIZE) {
        return Err(INTEGRITY);
    }
    let dir = tempfile::Builder::new()
        .prefix("dahagorae-")
        .tempdir()
        .map_err(|_| IO_ERROR)?;
    let path = dir.path().join(OFFICE_FILE);
    if !local_path(&path) {
        return Err(IO_ERROR);
    }
    let file = tokio::fs::File::create_new(path)
        .await
        .map_err(|_| IO_ERROR)?;
    let mut out = BufWriter::with_capacity(256 * 1024, file);
    let mut length = 0;
    let mut hash = Sha256::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
        if cancel.load(Ordering::Acquire) {
            return Err("다운로드 취소");
        }
        length += chunk.len() as u64;
        if length > SIZE {
            return Err(INTEGRITY);
        }
        hash.update(&chunk);
        out.write_all(&chunk).await.map_err(|_| IO_ERROR)?;
    }
    out.flush().await.map_err(|_| IO_ERROR)?;
    out.get_ref().sync_all().await.map_err(|_| IO_ERROR)?;
    if !valid_hash(length, hash) {
        return Err(INTEGRITY);
    }
    Ok(dir)
}

// Re-read the saved bytes with writes and deletion denied through launch.
fn verified_file(path: &Path) -> Result<File, &'static str> {
    if !local_path(path) || path.file_name().and_then(|n| n.to_str()) != Some(OFFICE_FILE) {
        return Err(INTEGRITY);
    }
    let mut file = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(path)
        .map_err(|_| IO_ERROR)?;
    if file.metadata().map_err(|_| IO_ERROR)?.len() != SIZE {
        return Err(INTEGRITY);
    }
    let mut hash = Sha256::new();
    let mut length = 0;
    let mut buf = vec![0; 256 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|_| IO_ERROR)?;
        if n == 0 {
            break;
        }
        length += n as u64;
        hash.update(&buf[..n]);
    }
    if !valid_hash(length, hash) {
        return Err(INTEGRITY);
    }
    Ok(file)
}

// Windows Attachment Services applies the local download policy before the
// second hash check. Keep the installer's own UI and all OS warnings.
fn run(
    dir: tempfile::TempDir,
    before: Availability,
    cancel: &AtomicBool,
    receipt: &InstallerReceipt,
    ticket: &crate::recovery::Ticket,
) -> InstallResult {
    use InstallResult::*;
    let path = dir.path().join(OFFICE_FILE);
    let setup = match Setup::prepare(&path, &URL, Options::Interactive) {
        Ok(setup) => setup,
        Err(reason) => return Failed(reason.into()),
    };
    let _file = match verified_file(&path) {
        Ok(file) => file,
        Err(reason) => return Failed(reason.into()),
    };
    let fresh = local_status();
    if fresh.state == State::Installed {
        return AlreadyCurrent(fresh);
    }
    if fresh.state == State::Unknown {
        return Unconfirmed(fresh.note);
    }
    if fresh.state != before.state || fresh.installed != before.installed {
        return Unconfirmed("다운로드 중 설치 상태가 변경됐습니다. 다시 확인하세요.".into());
    }
    if cancel.load(Ordering::Acquire) {
        return Cancelled;
    }
    match setup.launch(receipt, ticket) {
        Ok(code) => after_exit(code, local_status),
        Err(LaunchError::Protection(reason)) => Protected(reason.into()),
        Err(LaunchError::Blocked(code)) => {
            let hint = installer::advice(code).unwrap_or(BLOCKED);
            installer::failure(code, format!("{hint}\nWindows 오류 0x{code:08X}"))
        }
        Err(LaunchError::Unknown) => Stop("설치 프로그램 종료를 확인할 수 없습니다.".into()),
    }
}

pub(crate) async fn install(
    before: &Availability,
    cancel: Arc<AtomicBool>,
    ticket: crate::recovery::Ticket,
) -> InstallResult {
    use InstallResult::*;
    if cancel.load(Ordering::Acquire) {
        return Cancelled;
    }
    let dir = match download(&cancel).await {
        _ if cancel.load(Ordering::Acquire) => return Cancelled,
        Ok(dir) => dir,
        Err(reason) => return Failed(reason.into()),
    };
    let Some(guard) = InstallerGuard::acquire() else {
        return Stop("다른 설치가 끝나지 않았습니다.".into());
    };
    let before = before.clone();
    let stopped = cancel.clone();
    let receipt = InstallerReceipt::default();
    let exit = receipt.clone();
    let waiter = spawn_blocking(move || {
        let _guard = guard;
        run(dir, before, &stopped, &exit, &ticket)
    });
    InstallerGuard::wait(waiter, &cancel, receipt)
        .await
        .unwrap_or_else(InstallResult::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dahagorae_core::utility::{Action, Decision, Mode, decide};
    #[test]
    fn detects_only_ieumoffice_and_never_downgrades_or_overstates_freshness() {
        for name in ["IeumOffice", "이음오피스", "IeumOffice 0.14.2"] {
            assert!(matches_name(name));
        }
        for name in [
            "GenOffice",
            "IeumOffice Helper",
            "IeumOfficePlus",
            "Adobe Acrobat Reader",
            "IeumOffice-Setup-0.14.2.exe",
            "Microsoft Office",
            "이음오피스 뷰어",
        ] {
            assert!(!matches_name(name));
        }
        let check = |v: &str| {
            status(Some(Registration {
                version: Some(v.into()),
            }))
        };
        let missing = status(None);
        assert_eq!(
            decide(Mode::Ensure, &missing),
            Decision::Run(Action::Install)
        );
        assert!(matches!(decide(Mode::Updates, &missing), Decision::Skip(_)));
        assert_eq!(check("0.9.9").state, State::Update);
        for v in ["0.14.2", "0.14.2.0", "0.14.3", "1.0.0"] {
            let a = check(v);
            assert_eq!(a.state, State::Installed);
            assert!(a.latest.is_none());
            assert!(matches!(decide(Mode::Ensure, &a), Decision::Skip(_)));
        }
        for v in ["", "0.14", "0.14.2-beta", "0.14.2.0.1", "-1.2.3"] {
            assert_eq!(check(v).state, State::Unknown);
        }
        assert_eq!(
            status(Some(Registration { version: None })).state,
            State::Unknown
        );
    }
    #[test]
    fn failed_lookup_is_not_a_missing_or_installed_copy() {
        assert_eq!(read_status(Ok(None)).state, State::Missing);
        for result in [Err("조회 실패"), Ok(Some(Registration { version: None }))] {
            let a = read_status(result);
            assert_eq!(a.state, State::Unknown);
            assert!(a.installed.is_none());
            assert!(matches!(decide(Mode::Ensure, &a), Decision::Fail(_)));
        }
    }
    #[test]
    fn process_exit_always_rechecks_the_product_and_version() {
        use dahagorae_core::utility::{InstallResult::*, Restart};
        let registered = |v: &str| {
            read_status(Ok(Some(Registration {
                version: Some(v.into()),
            })))
        };
        for code in [0, 3010] {
            let mut checks = 0;
            let result = after_exit(code, || {
                checks += 1;
                registered("0.14.2")
            });
            assert_eq!(checks, 1);
            assert!(
                matches!(result, Verified(a, reboot) if a.state == State::Installed &&
                a.installed.as_deref()==Some("0.14.2") && reboot == (code==3010))
            );
            for check in [
                read_status(Ok(None)),
                registered("0.14.1"),
                registered("unknown"),
                Availability {
                    id: "Another.Office".into(),
                    ..registered("1.0.0")
                },
                Availability {
                    installed: None,
                    ..registered("0.14.2")
                },
            ] {
                let result = after_exit(code, || check);
                if code == 3010 {
                    assert!(
                        matches!(result, Reboot(Restart::PendingVerification, msg) if msg.contains("3010"))
                    );
                } else {
                    assert!(matches!(result, Unconfirmed(msg) if msg.contains("종료 코드 0")));
                }
            }
        }
        for code in [0, 1] {
            assert!(matches!(
                after_exit(code, || read_status(Err("조회 실패"))),
                Unconfirmed(_)
            ));
        }
        assert!(
            matches!(after_exit(3010, || read_status(Err("조회 실패"))), Reboot(Restart::PendingVerification, msg) if msg.contains("3010"))
        );
        assert!(
            matches!(after_exit(1641, || registered("0.14.2")), Reboot(Restart::Initiated, msg) if msg.contains("1641"))
        );
        assert!(
            matches!(after_exit(1602, || registered("0.14.2")), Dismissed(msg) if msg.contains("1602"))
        );
        assert!(
            matches!(after_exit(1223, || read_status(Ok(None))), Denied(msg) if msg.contains("UAC"))
        );
        assert!(matches!(after_exit(1, || read_status(Ok(None))), Failed(_)));
    }
    #[test]
    fn rejects_wrong_release_redirect_and_corrupt_files_without_launching() {
        assert!(URL.ends_with(&format!("/v{OFFICE_VERSION}/{OFFICE_FILE}")));
        assert_eq!(
            URL.as_str(),
            "https://github.com/pblsketch/ieumoffice/releases/download/v0.14.2/IeumOffice-Setup-0.14.2.exe"
        );
        assert!(trusted(&Url::parse(URL.as_str()).unwrap()));
        assert!(trusted(&Url::parse("https://release-assets.githubusercontent.com/github-production-release-asset/1416407565/hash?proof=1").unwrap()));
        for bad in [
            URL.replace("https:", "http:"),
            URL.replace("github.com", "github.com.invalid"),
            URL.replace("0.14.2", "0.14.3"),
            "https://release-assets.githubusercontent.com/other/repo".into(),
        ] {
            assert!(!trusted(&Url::parse(&bad).unwrap()));
        }
        assert!(!valid_hash(SIZE, Sha256::new()));
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(OFFICE_FILE);
        std::fs::write(&file, b"MZ-invalid").unwrap();
        assert!(verified_file(&file).is_err());
    }
    #[tokio::test]
    async fn pre_cancel_does_not_fetch_or_launch() {
        let dir = tempfile::tempdir().unwrap();
        let ticket = crate::recovery::test_ticket(dir.path(), &status(None));
        assert!(matches!(
            install(&status(None), Arc::new(AtomicBool::new(true)), ticket).await,
            InstallResult::Cancelled
        ));
    }
    #[tokio::test]
    #[ignore = "downloads and checks the pinned file in a temp folder, never launches it"]
    async fn live_ieumoffice_digest_only() {
        let dir = download(&AtomicBool::new(false)).await.unwrap();
        drop(verified_file(&dir.path().join(OFFICE_FILE)).unwrap());
    }
}
