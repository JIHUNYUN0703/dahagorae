//! One independent, publisher-authenticated recovery after a WinGet hash
//! mismatch. Never reuse the rejected payload or accept an IPC-supplied URL.
use super::{diagnostics::HASH_MISMATCH, registered_name};
use crate::{
    installer::{LaunchError, Options, Setup},
    native::native_x64,
    registry::{self, Registration},
    signature::{self, InstallerInfo},
    system::local_path,
    utilities::InstallerGuard,
};
use dahagorae_core::utility::{
    Action, App, Availability, InstallProgress, InstallResult, Section, Source, State, lookup,
};
use reqwest::{Client, StatusCode, redirect::Policy};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    os::windows::fs::OpenOptionsExt,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{sync::oneshot, task::spawn_blocking, time::timeout};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

const SIGNER: &str = "Bandisoft International Inc.";
const MAX_BYTES: usize = 64 * 1024 * 1024;
const IO_ERROR: &str = "공식 설치 파일을 로컬 임시 폴더에 안전하게 저장할 수 없습니다.";
const INVALID: &str = "설치 파일의 제품 또는 버전이 요청과 일치하지 않습니다.";
const NETWORK: &str = "반디소프트 공식 설치 파일을 받지 못했습니다.";
const CHANGED: &str =
    "설치 상태가 달라졌거나 확인되지 않아 실행을 중단했습니다. 버전을 다시 확인하세요.";

// Checked against the x64 installer entries in the Microsoft WinGet manifests.
// Both upstream installers use /S and request elevation in their own manifests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Product {
    id: &'static str,
    name: &'static str,
    url: &'static str,
    filename: &'static str,
}
const VIEW: Product = Product {
    id: "Bandisoft.BandiView",
    name: "BandiView",
    url: "https://bandisoft.app/bandiview/BANDIVIEW-SETUP-X64.EXE",
    filename: "BANDIVIEW-SETUP-X64.EXE",
};
const ZIP: Product = Product {
    id: "Bandisoft.Bandizip",
    name: "Bandizip",
    url: "https://bandisoft.app/bandizip/BANDIZIP-SETUP-STD-X64.EXE",
    filename: "BANDIZIP-SETUP-STD-X64.EXE",
};

pub(super) fn fallback(app: &App, package: &str, code: u32) -> Option<Product> {
    if code != HASH_MISMATCH
        || app.source != Source::Winget
        || app.section != Section::Standard
        || app.id != package
    {
        return None;
    }
    [VIEW, ZIP]
        .into_iter()
        .find(|product| product.id == package)
}

fn version(s: &str) -> Option<[u32; 4]> {
    let mut result = [0; 4];
    for (i, part) in s.split('.').enumerate() {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *result.get_mut(i)? = part.parse().ok()?;
    }
    (result[0] > 0).then_some(result)
}

impl Product {
    async fn download(self, cancel: &AtomicBool) -> Result<Vec<u8>, &'static str> {
        if !native_x64() {
            return Err("공식 자동 설치는 Windows x64에서만 지원합니다.");
        }
        let client = Client::builder()
            .user_agent("Dahagorae/0.3 (Windows desktop)")
            .https_only(true)
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|_| NETWORK)?;
        let mut response = client.get(self.url).send().await.map_err(|_| NETWORK)?;
        if response.status() != StatusCode::OK || response.url().as_str() != self.url {
            return Err(NETWORK);
        }
        let length = response.content_length();
        if length.is_some_and(|n| n == 0 || n > MAX_BYTES as u64) {
            return Err(INVALID);
        }
        let mut body = Vec::with_capacity(length.unwrap_or(0) as usize);
        while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
            if cancel.load(Ordering::Acquire) {
                return Err("다운로드 취소");
            }
            if chunk.len() > MAX_BYTES - body.len() {
                return Err(INVALID);
            }
            body.extend_from_slice(&chunk);
        }
        if !body.starts_with(b"MZ") || length.is_some_and(|n| n != body.len() as u64) {
            return Err(INVALID);
        }
        Ok(body)
    }

    // A valid signature by this company alone is not enough: both products
    // use the same signer. Check the signed setup description and version.
    fn identity(self, info: InstallerInfo, latest: &str) -> Result<String, &'static str> {
        let display = info
            .description
            .strip_prefix(self.name)
            .and_then(|s| s.strip_prefix(' '))
            .and_then(|s| s.strip_suffix(" Setup"))
            .ok_or(INVALID)?;
        if info.company != "Bandisoft"
            || version(display) != Some(info.version)
            || info.version < version(latest).ok_or(INVALID)?
        {
            return Err(INVALID);
        }
        Ok(display.to_owned())
    }

    // The closure is the only place where launch can happen. Keep the directory
    // and file pinned through process exit, then close handles before TempDir.
    fn with_verified<T>(
        self,
        body: &[u8],
        latest: &str,
        execute: impl FnOnce(&Setup, &Path, &str) -> T,
    ) -> Result<T, String> {
        let dir = tempfile::Builder::new()
            .prefix("dahagorae-bandisoft-")
            .tempdir()
            .map_err(|_| IO_ERROR)?;
        let path = dir.path().join(self.filename);
        if !local_path(&path) {
            return Err(IO_ERROR.into());
        }
        let _folder = File::options()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0 | FILE_FLAG_OPEN_REPARSE_POINT.0)
            .share_mode(FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0)
            .open(dir.path())
            .map_err(|_| IO_ERROR)?;
        {
            let mut file = File::options()
                .write(true)
                .create_new(true)
                .share_mode(0)
                .open(&path)
                .map_err(|_| IO_ERROR)?;
            file.write_all(body)
                .and_then(|_| file.sync_all())
                .map_err(|_| IO_ERROR)?;
        }
        let setup = Setup::prepare(&path, self.url, Options::BandisoftSilent)?;
        let mut file = File::options()
            .read(true)
            .share_mode(FILE_SHARE_READ.0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
            .open(&path)
            .map_err(|_| IO_ERROR)?;
        let metadata = file.metadata().map_err(|_| IO_ERROR)?;
        if !local_path(&path) || !metadata.is_file() || metadata.len() != body.len() as u64 {
            return Err(IO_ERROR.into());
        }
        // A local integrity check, independent of the rejected WinGet hash.
        let mut hash = Sha256::new();
        let mut buf = vec![0; 128 * 1024];
        loop {
            let n = file.read(&mut buf).map_err(|_| IO_ERROR)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        file.rewind().map_err(|_| IO_ERROR)?;
        if hash.finalize() != Sha256::digest(body) {
            return Err("다운로드 후 설치 파일이 변경됐습니다.".into());
        }
        let info = signature::verified_installer(&path, &file, SIGNER)?;
        let verified = self.identity(info, latest)?;
        Ok(execute(&setup, &path, &verified))
    }

    pub(super) async fn install(
        self,
        before: &Availability,
        action: Action,
        cancel: Arc<AtomicBool>,
        guard: InstallerGuard,
        progress: &mut InstallProgress<'_>,
        reason: String,
    ) -> InstallResult {
        use InstallResult::*;
        if cancel.load(Ordering::Acquire) {
            return Cancelled;
        }
        let Some(app) = lookup(self.id) else {
            return Failed(reason);
        };
        if before.id != self.id || before.package.as_deref() != Some(self.id) {
            return Failed(reason);
        }
        progress(format!(
            "WinGet 해시 불일치 → 공식 서명 검증 설치로 전환\n{reason}"
        ));
        let body = match self.download(&cancel).await {
            _ if cancel.load(Ordering::Acquire) => return Cancelled,
            Ok(body) => body,
            Err(error) => return ManualDownload(format!("{reason}\n{error}")),
        };
        progress(format!(
            "{} 공식 설치 파일 · Windows 서명 및 제품 확인 중",
            self.name
        ));
        let before = before.clone();
        let stopped = cancel.clone();
        let (verified, ready) = oneshot::channel();
        let worker = spawn_blocking(move || {
            let _guard = guard;
            if stopped.load(Ordering::Acquire) {
                return Ok(Cancelled);
            }
            self.with_verified(
                &body,
                before.latest.as_deref().unwrap_or_default(),
                |setup, _, target| {
                    let read =
                        || registry::confirmed_registration(|name| registered_name(app, name));
                    checked_run(&before, action, target, &stopped, read, || {
                        let _ = verified.send(target.to_owned());
                        setup.launch()
                    })
                },
            )
        });
        let finish = async {
            if let Ok(version) = ready.await {
                progress(format!(
                    "반디소프트 서명 확인 완료 · {} {version} 공식 설치 실행 중",
                    self.name
                ));
            }
            worker.await
        };
        match timeout(Duration::from_secs(1800), finish).await {
            Ok(Ok(Ok(Verified(item, reboot)))) => {
                let code = if reboot { 3010 } else { 0 };
                progress(format!(
                    "공식 설치 종료 코드 {code} · Windows 설치 버전 확인 완료"
                ));
                Verified(item, reboot)
            }
            Ok(Ok(Ok(result))) => result,
            Ok(Ok(Err(_))) if cancel.load(Ordering::Acquire) => Cancelled,
            Ok(Ok(Err(error))) => {
                ManualDownload(format!("{reason}\n공식 설치 파일 검증 실패 · {error}"))
            }
            _ => {
                // A timed-out waiter retains its lock and files until exit.
                // Prevent a slow verification from starting a new process later.
                cancel.store(true, Ordering::Release);
                Stop("공식 설치 진행 상태를 확인할 수 없어 남은 작업을 중단합니다.".into())
            }
        }
    }
}

// Re-read the exact product immediately before launch and again on exit.
// A concurrent install must not turn a fresh install into an upgrade.
fn checked_run(
    before: &Availability,
    action: Action,
    target: &str,
    cancel: &AtomicBool,
    read: impl Fn() -> Result<Option<Registration>, &'static str>,
    launch: impl FnOnce() -> Result<u32, LaunchError>,
) -> InstallResult {
    use InstallResult::*;
    let Some(expected) = version(target) else {
        return Failed(INVALID.into());
    };
    let current = |installed: String| Availability {
        id: before.id.clone(),
        package: before.package.clone(),
        state: State::Current,
        installed: Some(installed),
        latest: Some(target.into()),
        note: "Windows 등록 버전이 반디소프트 공식 설치 파일과 일치합니다.".into(),
    };
    let registered = match read() {
        Err(e) => return Unconfirmed(e.into()),
        Ok(Some(Registration { version: Some(s) })) if version(&s) == Some(expected) => {
            return AlreadyCurrent(current(s));
        }
        Ok(record) => record,
    };
    match (action, before.state, registered) {
        (Action::Install, State::Missing, None) if before.installed.is_none() => {}
        (Action::Upgrade, State::Update, Some(Registration { version: Some(old) }))
            if version(&old).is_some_and(|v| {
                v < expected && Some(v) == before.installed.as_deref().and_then(version)
            }) => {}
        _ => return Unconfirmed(CHANGED.into()),
    }
    if cancel.load(Ordering::Acquire) {
        return Cancelled;
    }
    let code = match launch() {
        Ok(code) => code,
        Err(LaunchError::Blocked(code)) => {
            let hint =
                super::diagnostics::hint(code).unwrap_or("Windows에서 설치 실행을 차단했습니다.");
            return Failed(format!(
                "공식 설치 실행 실패 · Windows 오류 0x{code:08X}\n{hint}"
            ));
        }
        Err(LaunchError::Unknown) => {
            return Stop("공식 설치 프로그램 종료를 확인할 수 없습니다.".into());
        }
    };
    let status = format!("공식 설치 종료 코드 {code} (0x{code:08X})");
    if code == 1641 {
        return Stop(format!(
            "{status}\n설치 프로그램이 다시 시작을 요청했습니다."
        ));
    }
    if !matches!(code, 0 | 3010) {
        let hint = super::diagnostics::hint(code).unwrap_or("공식 설치 프로그램이 실패했습니다.");
        return Failed(format!("{status}\n{hint}"));
    }
    match read() {
        Ok(Some(Registration { version: Some(s) })) if version(&s) == Some(expected) => {
            Verified(current(s), code == 3010)
        }
        _ => Unconfirmed(format!(
            "{status}\n설치 버전 {target}을 확인하지 못했습니다. 버전을 다시 확인하세요."
        )),
    }
}

#[cfg(test)]
mod tests;
