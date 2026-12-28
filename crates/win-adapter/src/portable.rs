//! Authenticode-verified portable programs. Files are staged separately and
//! installed by atomic replace only on confirmation. Nothing is auto-launched.
use crate::{
    signature::verified_version,
    system::{LEGACY_DATA_DIR, local_dir, local_path},
};
use dahagorae_core::utility::{App, Availability, State};
use reqwest::{Client, Url, redirect::Policy};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::{Builder, TempPath};

const MAX: usize = 16 * 1024 * 1024;
const PROCEXP: &str = "https://live.sysinternals.com/procexp64.exe";
const AUTORUNS: &str = "https://live.sysinternals.com/Autoruns64.exe";
const NETWORK: &str = "공식 배포처에 연결하지 못했습니다. 네트워크를 확인하세요.";
const RELEASE: &str = "안정 버전 또는 공식 파일의 해시를 확인하지 못했습니다.";
const FILE_ERROR: &str = "포터블 도구 파일을 저장할 수 없습니다. 사용 중인지 확인하세요.";
const LOCAL_ERROR: &str = "로컬 도구 폴더를 확인할 수 없습니다.";
const CHANGED: &str = "조회 후 기존 파일이 변경됐습니다. 다시 조회하세요.";

#[derive(Clone, Copy)]
struct Target {
    file: &'static str,
    publisher: &'static str,
}
fn target(app: &App) -> Result<Target, String> {
    let (file, publisher) = match app.id.as_str() {
        "procexp" => ("procexp64.exe", "Microsoft Corporation"),
        "autoruns" => ("Autoruns64.exe", "Microsoft Corporation"),
        _ => return Err(RELEASE.into()),
    };
    Ok(Target { file, publisher })
}
fn tools_dir(local: &Path) -> PathBuf {
    let current = local.join(r"Dahagorae\tools");
    let previous = local.join(LEGACY_DATA_DIR).join("tools");
    if !current.exists() && previous.is_dir() {
        return previous;
    }
    current
}

pub(crate) fn directory() -> Result<PathBuf, String> {
    let dir = tools_dir(&local_dir()?);
    if !local_path(&dir) {
        return Err(LOCAL_ERROR.into());
    }
    Ok(dir)
}
fn trusted(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.host_str() == Some("live.sysinternals.com")
}
pub(crate) fn client() -> Result<Client, String> {
    Client::builder()
        .user_agent("Dahagorae/0.3 (Windows desktop)")
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() >= 4 || !trusted(attempt.url()) {
                attempt.stop()
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|_| NETWORK.into())
}

async fn get(client: &Client, url: &str, limit: usize) -> Result<Vec<u8>, String> {
    let url = Url::parse(url).map_err(|_| RELEASE)?;
    if !trusted(&url) {
        return Err(RELEASE.into());
    }
    let mut response = client.get(url).send().await.map_err(|_| NETWORK)?;
    if !response.status().is_success() || !trusted(response.url()) {
        return Err(format!(
            "공식 배포처 응답 오류 · HTTP {}",
            response.status().as_u16()
        ));
    }
    if response.content_length().is_some_and(|n| n > limit as u64) {
        return Err("파일 크기 한도를 초과했습니다.".into());
    }
    let mut file = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
        if file.len() + chunk.len() > limit {
            return Err("파일 크기 한도를 초과했습니다.".into());
        }
        file.extend_from_slice(&chunk);
    }
    Ok(file)
}
fn sha256(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for b in Sha256::digest(bytes) {
        write!(&mut hex, "{b:02x}").unwrap();
    }
    hex
}
async fn download(client: &Client, app: &App) -> Result<Vec<u8>, String> {
    match app.id.as_str() {
        "procexp" => get(client, PROCEXP, MAX).await,
        "autoruns" => get(client, AUTORUNS, MAX).await,
        _ => Err(RELEASE.into()),
    }
}
fn display(version: [u32; 4]) -> String {
    let mut parts = version.to_vec();
    while parts.len() > 2 && parts.last() == Some(&0) {
        parts.pop();
    }
    parts
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

#[derive(PartialEq, Eq)]
struct Existing {
    version: [u32; 4],
    hash: String,
}
fn existing(path: &Path, publisher: &str) -> Result<Option<Existing>, String> {
    if !local_path(path) {
        return Err(LOCAL_ERROR.into());
    }
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Ok(m) if m.is_file() && m.len() <= MAX as u64 => (),
        _ => return Err(LOCAL_ERROR.into()),
    }
    let version = verified_version(path, publisher)?;
    let bytes = fs::read(path).map_err(|_| LOCAL_ERROR)?;
    Ok(Some(Existing {
        version,
        hash: sha256(&bytes),
    }))
}

pub(crate) fn installed_version(app: &App) -> Option<String> {
    let t = target(app).ok()?;
    existing(&directory().ok()?.join(t.file), t.publisher)
        .ok()?
        .map(|file| display(file.version))
}

pub(crate) struct Prepared {
    app: App,
    stage: TempPath,
    version: [u32; 4],
    hash: String,
    previous: Option<Existing>,
}
fn stage(app: &App, bytes: Vec<u8>) -> Result<(Availability, Prepared), String> {
    let target = target(app)?;
    if !bytes.starts_with(b"MZ") {
        return Err(RELEASE.into());
    }
    let mut tmp = Builder::new()
        .prefix("dahagorae-")
        .suffix(".exe")
        .tempfile()
        .map_err(|_| FILE_ERROR)?;
    tmp.write_all(&bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| FILE_ERROR)?;
    let stage = tmp.into_temp_path();
    let version = verified_version(&stage, target.publisher)?;
    let hash = sha256(&bytes);
    let previous = existing(&directory()?.join(target.file), target.publisher)?;
    let (state, note) = match &previous {
        None => (State::Missing, "전용 폴더에 설치되지 않았습니다."),
        Some(old) if old.hash == hash => (State::Current, "서명과 파일 해시가 일치합니다."),
        Some(old) if old.version < version => {
            (State::Update, "더 높은 버전의 서명된 파일이 있습니다.")
        }
        _ => (
            State::Unknown,
            "기존 버전이 더 높거나 동일 버전의 파일이 다릅니다. 덮어쓰지 않습니다.",
        ),
    };
    let result = Availability {
        id: app.id.clone(),
        package: None,
        state,
        installed: previous.as_ref().map(|p| display(p.version)),
        latest: Some(display(version)),
        note: note.into(),
    };
    Ok((
        result,
        Prepared {
            app: app.clone(),
            stage,
            version,
            hash,
            previous,
        },
    ))
}
pub(crate) async fn prepare(
    client: &Client,
    app: &App,
) -> Result<(Availability, Prepared), String> {
    let bytes = download(client, app).await?;
    let app = app.clone();
    tokio::task::spawn_blocking(move || stage(&app, bytes))
        .await
        .map_err(|_| FILE_ERROR)?
}

impl Prepared {
    pub(crate) fn install(self) -> Result<Availability, String> {
        let dir = directory()?;
        fs::create_dir_all(&dir).map_err(|_| FILE_ERROR)?;
        self.install_into(&dir)
    }
    fn install_into(self, dir: &Path) -> Result<Availability, String> {
        let target = target(&self.app)?;
        let path = dir.join(target.file);
        if !local_path(dir) || !local_path(&path) {
            return Err(LOCAL_ERROR.into());
        }
        if self
            .previous
            .as_ref()
            .is_some_and(|p| p.version >= self.version)
        {
            return Err(CHANGED.into());
        }
        let bytes = fs::read(&self.stage).map_err(|_| FILE_ERROR)?;
        if sha256(&bytes) != self.hash {
            return Err(CHANGED.into());
        }
        let mut tmp = Builder::new()
            .prefix(".verified-")
            .suffix(".exe")
            .tempfile_in(dir)
            .map_err(|_| FILE_ERROR)?;
        tmp.write_all(&bytes)
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|_| FILE_ERROR)?;
        let staged = tmp.into_temp_path();
        if verified_version(&staged, target.publisher)? != self.version
            || existing(&path, target.publisher)? != self.previous
        {
            return Err(CHANGED.into());
        }
        if self.previous.is_none() {
            staged.persist_noclobber(&path)
        } else {
            staged.persist(&path)
        }
        .map_err(|_| FILE_ERROR)?;
        let actual = existing(&path, target.publisher)?.ok_or(FILE_ERROR)?;
        if actual.hash != self.hash || actual.version != self.version {
            return Err(FILE_ERROR.into());
        }
        Ok(Availability {
            id: self.app.id,
            package: None,
            state: State::Current,
            installed: Some(display(self.version)),
            latest: Some(display(self.version)),
            note: "전용 폴더에 저장하고 서명과 버전을 확인했습니다.".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dahagorae_core::utility::lookup;

    #[test]
    fn portable_tools_prefer_current_folder_and_reuse_previous_installations() {
        let dir = tempfile::tempdir().unwrap();
        let local = dir.path();
        let current = local.join("Dahagorae").join("tools");
        let previous = local.join(LEGACY_DATA_DIR).join("tools");
        assert_eq!(tools_dir(local), current);
        fs::create_dir_all(&previous).unwrap();
        assert_eq!(tools_dir(local), previous);
        fs::create_dir_all(&current).unwrap();
        assert_eq!(tools_dir(local), current);
    }
    #[test]
    fn allowlist_and_asset_integrity() {
        for good in [PROCEXP, AUTORUNS] {
            assert!(trusted(&Url::parse(good).unwrap()));
        }
        for bad in [
            "http://live.sysinternals.com/a",
            "https://live.sysinternals.com.evil.test/a",
            "https://evil@live.sysinternals.com/a",
            "https://live.sysinternals.com:123/a",
            "https://github.com/a",
            "file:///C:/file",
        ] {
            assert!(!trusted(&Url::parse(bad).unwrap()));
        }
    }
    #[test]
    fn unsigned_bytes_are_rejected() {
        assert!(stage(lookup("procexp").unwrap(), b"MZ-invalid".to_vec()).is_err());
    }
    #[tokio::test]
    #[ignore = "downloads signed files into a temporary directory, never launches them"]
    async fn live_portable_staging() {
        let client = client().unwrap();
        let mut failures = vec![];
        for id in ["procexp", "autoruns"] {
            match prepare(&client, lookup(id).unwrap()).await {
                Ok((status, mut p)) => {
                    println!("{status:?}");
                    p.previous = None;
                    let temp = tempfile::tempdir().unwrap();
                    assert_eq!(p.install_into(temp.path()).unwrap().state, State::Current);
                }
                Err(msg) => failures.push((id, msg)),
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }
}
