mod bandisoft;
mod diagnostics;
use crate::{
    registry::{self, Registration},
    system::system_dir,
};
use dahagorae_core::{
    catalog::WHALE_ID,
    utility::{Action, App, Availability, InstallProgress, InstallResult, State},
};
use diagnostics::Output;
use std::{
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::PathBuf,
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{process::Command, time::timeout};
use windows::{
    Win32::{
        Foundation::ERROR_INSUFFICIENT_BUFFER,
        Storage::Packaging::Appx::{GetPackagePathByFullName, GetPackagesByPackageFamily},
        System::Threading::CREATE_NO_WINDOW,
    },
    core::{PWSTR, w},
};

const UNAVAILABLE: &str =
    "WinGet을 찾을 수 없습니다. Microsoft Store에서 앱 설치 관리자를 설치하거나 업데이트하세요.";
const BAD_SOURCE: &str =
    "공식 WinGet 원본을 확인하지 못했습니다. 앱 설치 관리자와 winget 원본 상태를 확인하세요.";
const NOT_FOUND: u32 = 0x8a150014;
const NOT_APPLICABLE: u32 = 0x8a15002b;
const PENDING_RESTART: u32 = 0x8a150109;

fn locate() -> Option<PathBuf> {
    // Resolve the OS-registered App Installer package for this user. Do not
    // search PATH or start a winget.exe placed next to the portable app.
    unsafe {
        let family = w!("Microsoft.DesktopAppInstaller_8wekyb3d8bbwe");
        let (mut count, mut len) = (0, 0);
        if GetPackagesByPackageFamily(family, &mut count, None, &mut len, None)
            != ERROR_INSUFFICIENT_BUFFER
            || count == 0
            || count > 64
            || len > 65536
        {
            return None;
        }
        let mut names = vec![PWSTR::null(); count as usize];
        let mut buf = vec![0u16; len as usize];
        GetPackagesByPackageFamily(
            family,
            &mut count,
            Some(names.as_mut_ptr()),
            &mut len,
            Some(PWSTR(buf.as_mut_ptr())),
        )
        .ok()
        .ok()?;
        for name in names.into_iter().take(count as usize) {
            if name.is_null() {
                continue;
            }
            let mut path = vec![0u16; 32768];
            let mut size = path.len() as u32;
            if GetPackagePathByFullName(name, &mut size, Some(PWSTR(path.as_mut_ptr()))).is_ok()
                && size > 1
            {
                let exe = PathBuf::from(OsString::from_wide(&path[..size as usize - 1]))
                    .join("winget.exe");
                if exe.is_absolute() && exe.is_file() {
                    return Some(exe);
                }
            }
        }
    }
    None
}

fn official(stdout: &str) -> bool {
    stdout
        .lines()
        .filter_map(|line| {
            serde_json::from_str::<serde_json::Value>(line.trim().trim_start_matches('\u{feff}'))
                .ok()
        })
        .any(|source| {
            source["Name"] == "winget"
                && source["Type"] == "Microsoft.PreIndexed.Package"
                && source["Arg"].as_str().is_some_and(|s| {
                    s.trim_end_matches('/') == "https://cdn.winget.microsoft.com/cache"
                })
                && source["Identifier"] == "Microsoft.Winget.Source_8wekyb3d8bbwe"
        })
}

fn valid_version(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes().any(|b| b.is_ascii_digit())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
}
fn latest_version(output: &str, id: &str) -> Option<String> {
    if !output.contains(&format!("[{id}]")) {
        return None;
    }
    let mut lines = output.lines().map(str::trim);
    lines.find(|s| s.len() >= 3 && s.bytes().all(|c| c == b'-'))?;
    lines
        .find(|s| !s.is_empty())
        .filter(|s| valid_version(s))
        .map(String::from)
}
fn equivalent(a: &str, b: &str) -> bool {
    fn components(s: &str) -> Option<Vec<u64>> {
        let mut parts = s
            .split('.')
            .map(str::parse)
            .collect::<Result<Vec<u64>, _>>()
            .ok()?;
        while parts.last() == Some(&0) {
            parts.pop();
        }
        Some(parts)
    }
    a == b
        || components(a)
            .zip(components(b))
            .is_some_and(|(a, b)| a == b)
}

fn interpret(app: &App, package: &str, latest: String, code: u32, output: &str) -> Availability {
    let mut a = Availability {
        id: app.id.clone(),
        package: Some(package.to_string()),
        state: State::Unknown,
        installed: None,
        latest: Some(latest.clone()),
        note: "설치 버전을 확정할 수 없어 자동 변경에서 제외했습니다.".into(),
    };
    if code == NOT_FOUND {
        a.state = State::Missing;
        a.note = "WinGet에서 설치 이력을 찾지 못했습니다.".into();
        return a;
    }
    if code != 0 {
        return Availability::unavailable(app, format!("설치 목록 조회 실패 · 0x{code:08X}"));
    }
    // Localized headings, progress spinners and package display names are not
    // parsed. Only a full, exact ID and the version cells following it count.
    let mut matches = output.lines().filter_map(|line| {
        let cells = line.split_whitespace().collect::<Vec<_>>();
        let idx = cells.iter().rposition(|&cell| cell == package)?;
        let current = *cells.get(idx + 1)?;
        Some((current, cells.get(idx + 2).copied()))
    });
    let Some((current, candidate)) = matches.next() else {
        return a;
    };
    if matches.next().is_some() || !valid_version(current) {
        return a;
    }
    a.installed = Some(current.into());
    if equivalent(current, &latest) {
        a.state = State::Current;
        a.note = "WinGet 최신 버전과 일치합니다.".into();
    } else if let Some(available) = candidate.filter(|s| valid_version(s) && *s != current) {
        a.state = State::Update;
        a.latest = Some(available.into());
        a.note = "이 PC에 제공되는 업데이트가 있습니다.".into();
    } else {
        a.note = "버전이 다르지만 WinGet에서 적용 가능한 업데이트를 제공하지 않습니다.".into();
    }
    a
}

fn registered_name(app: &App, name: &str) -> bool {
    if app.name.eq_ignore_ascii_case(name) {
        return true;
    }
    let lower = name.to_lowercase();
    let name = lower.as_str();
    match app.id.as_str() {
        "Kakao.KakaoTalk" => matches!(name, "kakaotalk" | "kakao talk" | "카카오톡 pc"),
        "Bandisoft.Bandizip" => name == "bandizip",
        "Bandisoft.BandiView" => name == "bandiview",
        WHALE_ID => matches!(name, "naver whale" | "네이버 웨일" | "naver 웨일"),
        "Daum.PotPlayer" => matches!(
            name,
            "potplayer"
                | "potplayer-64 bits"
                | "팟플레이어-64비트"
                | "팟플레이어-64 bits"
                | "potplayer (64-bit)"
        ),
        "Mozilla.Firefox" => name == "mozilla firefox" || name.starts_with("mozilla firefox ("),
        "7zip.7zip" => {
            name.starts_with("7-zip ") && name.as_bytes().get(6).is_some_and(u8::is_ascii_digit)
        }
        "Adobe.Acrobat.Reader.64-bit" => {
            name.starts_with("adobe acrobat reader") || name == "adobe acrobat (64-bit)"
        }
        "Notepad++.Notepad++" => name.starts_with("notepad++ ("),
        "Microsoft.PowerToys" => {
            name.starts_with("powertoys (") || name.starts_with("microsoft powertoys")
        }
        "VideoLAN.VLC" => name == "vlc media player",
        "OBSProject.OBSStudio" => matches!(name, "obs-studio" | "obs studio (64bit)"),
        "CPUID.CPU-Z" => name.starts_with("cpuid cpu-z"),
        "TechPowerUp.GPU-Z" => name.starts_with("techpowerup gpu-z"),
        "REALiX.HWiNFO" => name.starts_with("hwinfo64") || name.starts_with("hwinfo® 64"),
        "CrystalDewWorld.CrystalDiskInfo" => name.starts_with("crystaldiskinfo "),
        "CrystalDewWorld.CrystalDiskMark" => name.starts_with("crystaldiskmark "),
        "Microsoft.VisualStudioCode" => matches!(
            name,
            "microsoft visual studio code" | "microsoft visual studio code (user)"
        ),
        "Git.Git" => name.starts_with("git version "),
        "Microsoft.OneDrive" => name == "microsoft onedrive",
        _ => false,
    }
}

fn reconcile(mut item: Availability, record: Option<Registration>) -> Availability {
    if item.state == State::Missing
        && let Some(record) = record
    {
        item.installed = record.version.filter(|v| valid_version(v));
        item.package = None;
        item.state = State::Unknown;
        item.note = "Windows 설치 목록에는 있지만 WinGet에서 일치하는 패키지를 찾지 못했습니다. 중복 설치를 생략합니다. 앱 자체 업데이트를 확인하세요.".into();
    }
    item
}

/// A local registration can report an installed version, never authorize
/// an install or assert that the official channel is up to date.
pub(crate) async fn whale_fallback(app: &App, item: Availability) -> Availability {
    let record = if item.installed.is_none() {
        let app = app.clone();
        tokio::task::spawn_blocking(move || {
            registry::confirmed_registration(|name| registered_name(&app, name))
        })
        .await
        .ok()
        .and_then(Result::ok)
        .flatten()
    } else {
        None
    };
    whale_registration_status(item, record)
}

fn whale_registration_status(mut item: Availability, record: Option<Registration>) -> Availability {
    if let Some(record) = record {
        item.installed = record.version.filter(|v| valid_version(v));
    }
    item.package = None;
    if item.installed.is_some() {
        item.state = State::Unknown;
    }
    item.note
        .push_str(" 웨일 공식 다운로드에서 직접 확인하세요.");
    item
}

fn allowed_package(app: &App, action: Action, package: &str) -> bool {
    package == app.id || (action == Action::Upgrade && app.alternate == Some(package))
}

fn install_args(id: &str, action: Action) -> Vec<&str> {
    let verb = match action {
        Action::Install => "install",
        Action::Upgrade => "upgrade",
    };
    let mut args = vec![
        verb,
        "--id",
        id,
        "--exact",
        "--source",
        "winget",
        "--silent",
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--disable-interactivity",
    ];
    // Do not let an install silently turn into an upgrade across a concurrent change.
    if action == Action::Install {
        args.push("--no-upgrade");
    }
    args
}

#[derive(Debug)]
pub struct Winget {
    exe: PathBuf,
    cwd: PathBuf,
}
impl Winget {
    pub async fn connect(refresh: bool) -> Result<Self, String> {
        let cli = Self {
            exe: locate().ok_or(UNAVAILABLE)?,
            cwd: system_dir()?,
        };
        cli.verify_source().await?;
        if refresh {
            let refresh = cli
                .output(
                    &[
                        "source",
                        "update",
                        "--name",
                        "winget",
                        "--disable-interactivity",
                    ],
                    90,
                )
                .await?;
            if refresh.code != 0 {
                return Err(refresh.failure("목록 갱신 실패"));
            }
            cli.verify_source().await?;
        }
        Ok(cli)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(&self.exe);
        cmd.args(args)
            .current_dir(&self.cwd)
            .creation_flags(CREATE_NO_WINDOW.0)
            .stdin(Stdio::null());
        cmd
    }

    async fn output(&self, args: &[&str], limit: u64) -> Result<Output, String> {
        let raw = timeout(
            Duration::from_secs(limit),
            self.command(args).kill_on_drop(true).output(),
        )
        .await
        .map_err(|_| "WinGet 조회 시간이 초과됐습니다.")?
        .map_err(diagnostics::launch_error)?;
        if raw.stdout.len() + raw.stderr.len() > 4 * 1024 * 1024 {
            return Err("WinGet 응답이 너무 큽니다.".into());
        }
        Ok(Output {
            code: raw.status.code().unwrap_or(-1) as u32,
            stdout: String::from_utf8_lossy(&raw.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&raw.stderr).into_owned(),
        })
    }
    async fn verify_source(&self) -> Result<(), String> {
        let output = self
            .output(
                &[
                    "source",
                    "export",
                    "--name",
                    "winget",
                    "--disable-interactivity",
                ],
                20,
            )
            .await?;
        if output.code != 0 {
            Err(output.failure("원본 확인 실패"))
        } else if official(&output.stdout) {
            Ok(())
        } else {
            Err(BAD_SOURCE.into())
        }
    }

    pub async fn inspect(&self, app: &App) -> Result<Availability, String> {
        let primary = self.inspect_package(app, &app.id).await?;
        if primary.state != State::Missing {
            return Ok(primary);
        }
        if let Some(id) = app.alternate {
            let alternate = self.inspect_package(app, id).await?;
            if alternate.state != State::Missing {
                return Ok(alternate);
            }
        }
        let check = app.clone();
        let local = tokio::task::spawn_blocking(move || {
            registry::registered_app(|name| registered_name(&check, name))
        })
        .await
        .map_err(|_| "Windows 설치 목록 확인 중 오류가 발생했습니다.")??;
        Ok(reconcile(primary, local))
    }

    async fn inspect_package(&self, app: &App, package: &str) -> Result<Availability, String> {
        let versions = self
            .output(
                &[
                    "show",
                    "--id",
                    package,
                    "--exact",
                    "--source",
                    "winget",
                    "--versions",
                    "--disable-interactivity",
                ],
                35,
            )
            .await?;
        if versions.code != 0 {
            return Err(versions.failure("최신 버전 조회 실패"));
        }
        let latest = latest_version(&versions.stdout, package)
            .ok_or("최신 버전 형식을 확인할 수 없습니다.")?;
        let list = self
            .output(
                &[
                    "list",
                    "--id",
                    package,
                    "--exact",
                    "--source",
                    "winget",
                    "--disable-interactivity",
                ],
                35,
            )
            .await?;
        // 'list' returning no match means missing, whereas the same code
        // for 'show', install or upgrade is a package lookup failure.
        if !matches!(list.code, 0 | NOT_FOUND) {
            return Err(list.failure("설치 목록 조회 실패"));
        }
        Ok(interpret(app, package, latest, list.code, &list.stdout))
    }

    pub async fn install(
        &self,
        app: &App,
        action: Action,
        before: &Availability,
        cancel: Arc<AtomicBool>,
        progress: &mut InstallProgress<'_>,
    ) -> InstallResult {
        use InstallResult::*;
        let Some(id) = before
            .package
            .as_deref()
            .filter(|id| allowed_package(app, action, id))
        else {
            return Failed("설치할 패키지 ID가 일치하지 않습니다.".into());
        };
        let source = self.verify_source().await;
        if cancel.load(Ordering::Acquire) {
            return Cancelled;
        }
        if let Err(e) = source {
            return Failed(e);
        }
        let Some(guard) = crate::utilities::InstallerGuard::acquire() else {
            return Stop("다른 설치가 끝나지 않았습니다.".into());
        };
        let mut cmd = self.command(&install_args(id, action));
        // Let the installer finish even if a long-running job exceeds the UI
        // deadline. Retain the install lock and don't run subsequent jobs.
        let wait = tokio::spawn(async move {
            let result = diagnostics::run_installer(&mut cmd).await;
            (result, guard)
        });
        let (output, guard) = match timeout(Duration::from_secs(1800), wait).await {
            Ok(Ok((Ok(output), guard))) => (output, guard),
            Err(_) => {
                return Stop(
                    "30분 경과 · 설치 프로그램을 종료하지 않았습니다. 완료 여부를 확인하세요."
                        .into(),
                );
            }
            Ok(Ok((Err(error), _))) => return Failed(diagnostics::launch_error(error)),
            Ok(Err(_)) => return Stop("WinGet 실행 결과를 확인하지 못했습니다.".into()),
        };
        let code = output.code;
        let restart = matches!(code, PENDING_RESTART | 3010);
        // Only an actual install/upgrade exit code can enter this path.
        // Never inspect localized text, a source failure or a lookup error.
        if let Some(product) = bandisoft::fallback(app, id, code) {
            let reason = output.failure(match action {
                Action::Install => "설치 실패",
                Action::Upgrade => "업데이트 실패",
            });
            return product
                .install(before, action, cancel, guard, progress, reason)
                .await;
        }
        drop(guard);
        if let Some(failure) = install_failure(&output, action) {
            return failure;
        }
        let after = self.inspect_package(app, id).await;
        match after {
            Ok(a) if a.state == State::Current && code == NOT_APPLICABLE => AlreadyCurrent(a),
            Ok(a) if a.state == State::Current => Verified(a, restart),
            Err(detail) if restart => {
                Unconfirmed(format!("재부팅 후 설치 상태를 다시 확인하세요.\n{detail}"))
            }
            Err(detail) => Unconfirmed(format!("설치 후 버전을 확인하지 못했습니다.\n{detail}")),
            Ok(_) if restart => Unconfirmed("재부팅 후 설치 상태를 다시 확인하세요.".into()),
            _ if code == NOT_APPLICABLE => {
                Unconfirmed("적용할 업데이트가 없습니다. 버전을 다시 확인하세요.".into())
            }
            _ => Unconfirmed(
                "설치 명령 종료 · 새 버전을 확인할 수 없습니다. 다시 조회하세요.".into(),
            ),
        }
    }
}

fn install_failure(output: &Output, action: Action) -> Option<InstallResult> {
    if matches!(output.code, 0 | NOT_APPLICABLE | PENDING_RESTART | 3010) {
        return None;
    }
    let message = output.failure(match action {
        Action::Install => "설치 실패",
        Action::Upgrade => "업데이트 실패",
    });
    Some(if matches!(output.code, 0x8a15010b | 1641) {
        InstallResult::Stop(message)
    } else {
        InstallResult::Failed(message)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dahagorae_core::utility::{Mode, Phase, Queue, UtilityPort, lookup};

    #[test]
    fn install_exit_codes_keep_recheck_and_stop_semantics() {
        let result = |code| {
            install_failure(
                &Output {
                    code,
                    stdout: String::new(),
                    stderr: String::new(),
                },
                Action::Upgrade,
            )
        };
        for code in [0, NOT_APPLICABLE, PENDING_RESTART, 3010] {
            assert!(result(code).is_none());
        }
        for code in [0x8a15010b, 1641] {
            assert!(
                matches!(result(code), Some(InstallResult::Stop(s)) if s.contains("종료 코드"))
            );
        }
        for code in [
            0x8a15010a, 0x800704c7, 0x8a15010c, 0x8a150014, 0x8a150008, 123,
        ] {
            assert!(
                matches!(result(code), Some(InstallResult::Failed(s)) if s.contains(&format!("0x{code:08X}")))
            );
        }
    }

    #[tokio::test]
    async fn hash_failure_survives_the_next_job_in_both_queue_views_and_only_retries_the_failure() {
        struct Batch;
        impl UtilityPort for Batch {
            async fn inspect(&self, app: &App) -> Availability {
                interpret(app, &app.id, "8.06".into(), NOT_FOUND, "")
            }
            async fn install(
                &self,
                app: &App,
                action: Action,
                _: &Availability,
                progress: &mut InstallProgress<'_>,
            ) -> InstallResult {
                if app.id == "Bandisoft.BandiView" {
                    assert_eq!(action, Action::Install);
                    let output = Output {
                        code: diagnostics::HASH_MISMATCH,
                        stdout: "Installer hash does not match.".into(),
                        stderr: String::new(),
                    };
                    assert!(bandisoft::fallback(app, &app.id, output.code).is_some());
                    let reason = output.failure("설치 실패");
                    progress(format!(
                        "WinGet 해시 불일치 → 공식 서명 검증 설치로 전환\n{reason}"
                    ));
                    return InstallResult::ManualDownload(format!(
                        "{reason}\n공식 설치 파일 검증 실패"
                    ));
                }
                InstallResult::Verified(
                    interpret(
                        app,
                        &app.id,
                        "8.02".into(),
                        0,
                        "Bandizip Bandisoft.Bandizip 8.02",
                    ),
                    false,
                )
            }
        }
        let ids = ["Bandisoft.BandiView", "Bandisoft.Bandizip"].map(str::to_owned);
        let mut queue = Queue::new(&ids, Mode::Ensure).unwrap();
        let mut switching = false;
        queue
            .run(
                &Batch,
                || false,
                |snapshot| {
                    if snapshot
                        .log
                        .last()
                        .is_some_and(|row| row.message.starts_with("WinGet 해시 불일치"))
                    {
                        assert_eq!(snapshot.done, 0);
                        assert_eq!(snapshot.jobs[0].phase, Phase::Installing);
                        assert!(!snapshot.jobs[0].manual_download);
                        switching = true;
                    }
                },
            )
            .await;
        assert!(switching);
        assert!(!queue.stopping);
        assert_eq!(queue.done, 2);
        assert_eq!(queue.retry_ids(), [ids[0].clone()]);
        let failure = &queue.jobs[0];
        assert_eq!(failure.phase, Phase::Failed);
        assert!(failure.manual_download);
        assert_eq!(
            queue.log.iter().filter(|row| row.manual_download).count(),
            1
        );
        assert_eq!(
            serde_json::to_value(failure).unwrap()["manualDownload"],
            true
        );
        assert!(failure.message.contains("0x8A150011"));
        assert!(failure.message.contains("Installer hash does not match."));
        assert_eq!(failure.version.as_ref().unwrap().state, State::Missing);
        assert_eq!(
            queue
                .log
                .iter()
                .find(|e| e.phase == Phase::Failed)
                .unwrap()
                .message,
            failure.message
        );
        assert_eq!(queue.log.last().unwrap().phase, Phase::Succeeded);
    }

    #[test]
    fn bandisoft_packages_keep_the_manifest_switches_and_exact_version_detection() {
        for (package, version, display) in [
            ("Bandisoft.BandiView", "8.06", "BandiView"),
            ("Bandisoft.Bandizip", "8.02", "Bandizip"),
        ] {
            let app = lookup(package).unwrap();
            assert!(registered_name(app, display));
            assert!(!registered_name(app, &format!("{display} Beta")));
            assert_eq!(
                interpret(
                    app,
                    package,
                    version.into(),
                    0,
                    &format!("{display} {package} {version}")
                )
                .state,
                State::Current
            );
            for action in [Action::Install, Action::Upgrade] {
                let args = install_args(package, action);
                assert_eq!(
                    &args[1..7],
                    ["--id", package, "--exact", "--source", "winget", "--silent"]
                );
                assert_eq!(args.contains(&"--no-upgrade"), action == Action::Install);
                assert!(!args.iter().any(|arg| matches!(
                    *arg,
                    "--force" | "--ignore-security-hash" | "--override"
                )));
            }
        }
    }

    #[tokio::test]
    #[ignore = "Read-only Winget checks and temporary downloads of two x64 packages. No installer is launched."]
    async fn live_bandisoft_download_only() {
        let cli = Winget::connect(false).await.unwrap();
        for id in ["Bandisoft.BandiView", "Bandisoft.Bandizip"] {
            let app = lookup(id).unwrap();
            let status = cli.inspect(app).await.unwrap();
            let version = status.latest.unwrap();
            let directory = tempfile::tempdir().unwrap();
            let mut command = cli.command(&[
                "download",
                "--id",
                id,
                "--exact",
                "--source",
                "winget",
                "--version",
                &version,
                "--architecture",
                "x64",
                "--skip-dependencies",
                "--disable-interactivity",
                "--accept-package-agreements",
                "--accept-source-agreements",
                "--download-directory",
                directory.path().to_str().unwrap(),
            ]);
            let output = timeout(
                Duration::from_secs(120),
                diagnostics::run_installer(command.kill_on_drop(true)),
            )
            .await
            .unwrap()
            .unwrap();
            let switch = bandisoft::fallback(app, id, output.code).is_some();
            println!(
                "{id} {version} {:?} 0x{:08X} signed recovery={switch}",
                status.state, output.code
            );
            if output.code == diagnostics::HASH_MISMATCH {
                assert!(switch);
                let Some(InstallResult::Failed(message)) =
                    install_failure(&output, Action::Install)
                else {
                    panic!("hash bypassed")
                };
                assert!(message.contains("SHA-256") && message.contains("0x8A150011"));
                assert!(message.contains("stdout ·") || message.contains("stderr ·"));
                println!("{message}");
            } else {
                assert!(!switch);
                assert_eq!(output.code, 0, "{output:?}");
                let path = std::fs::read_dir(directory.path())
                    .unwrap()
                    .map(|entry| entry.unwrap().path())
                    .find(|p| {
                        p.extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
                    })
                    .expect("verified installer file");
                let numbers =
                    crate::signature::verified_version(&path, "Bandisoft International Inc.")
                        .unwrap();
                assert!(equivalent(
                    &version,
                    &numbers.map(|n| n.to_string()).join(".")
                ));
                println!("WinGet hash verified, Authenticode publisher and version verified");
            }
        }
    }

    #[test]
    fn only_the_official_source() {
        let good = r#"{"Arg":"https://cdn.winget.microsoft.com/cache","Name":"winget","Identifier":"Microsoft.Winget.Source_8wekyb3d8bbwe","Type":"Microsoft.PreIndexed.Package"}"#;
        assert!(official(good));
        assert!(!official(&good.replace("cdn.", "cdn.other.")));
        assert!(!official(&good.replace("8wekyb3d8bbwe", "0")));
    }
    #[test]
    fn localized_ambiguous_truncated_and_uninstalled() {
        let app = lookup("Git.Git").unwrap();
        let latest =
            latest_version("찾음 [Git.Git]\r\n버전\r\n------\r\n26.3\r\n25.2", &app.id).unwrap();
        let check = |code, text: &str| interpret(app, &app.id, latest.clone(), code, text).state;
        assert_eq!(check(0, "Git Git.Git 25.00 26.3"), State::Update);
        assert_eq!(check(0, "Git Git.Git 26.03.0"), State::Current);
        assert_eq!(check(0, "Git Git.Git Unknown 26.3"), State::Unknown);
        assert_eq!(check(0, "Git Git.G… 26.03"), State::Unknown);
        assert_eq!(
            check(0, "Git Git.Git 25.00\nGit Git.Git 25.01"),
            State::Unknown
        );
        assert_eq!(check(NOT_FOUND, ""), State::Missing);
        assert_eq!(check(1, ""), State::Unavailable);
        assert_eq!(check(0, "Git Git.Git 27.00"), State::Unknown);
        assert!(latest_version("[other]\n----\n1.0", &app.id).is_none());
    }
    #[test]
    fn whale_uses_only_the_stable_package_and_checks_versions() {
        let app = lookup(WHALE_ID).unwrap();
        let latest = latest_version(
            "찾음 네이버 웨일 [NAVER.Whale]\n버전\n------\n5.41.429.8\n5.41.429.7",
            WHALE_ID,
        )
        .unwrap();
        let status = |code, data: &str| interpret(app, WHALE_ID, latest.clone(), code, data);
        let update = status(
            0,
            "네이버 웨일  NAVER.Whale  5.41.429.7  5.41.429.8  winget",
        );
        assert_eq!(update.state, State::Update);
        assert_eq!(update.installed.as_deref(), Some("5.41.429.7"));
        assert_eq!(update.latest.as_deref(), Some("5.41.429.8"));
        assert_eq!(
            status(0, "Naver Whale NAVER.Whale 5.41.429.8").state,
            State::Current
        );
        assert_eq!(
            status(0, "Naver Whale Beta NAVER.Whale.Beta 5.41.429.8").state,
            State::Unknown
        );
        assert_eq!(status(NOT_FOUND, "").state, State::Missing);
        for (action, verb) in [(Action::Install, "install"), (Action::Upgrade, "upgrade")] {
            assert!(allowed_package(app, action, WHALE_ID));
            assert!(!allowed_package(app, action, "NAVER.Whale.Beta"));
            assert_eq!(
                &install_args(WHALE_ID, action)[..6],
                &[verb, "--id", "NAVER.Whale", "--exact", "--source", "winget"]
            );
        }
    }

    #[test]
    fn whale_local_version_is_informational_and_prevents_duplicate_install() {
        use dahagorae_core::utility::{Decision, Mode, decide};
        let whale = lookup(WHALE_ID).unwrap();
        for name in ["NAVER Whale", "네이버 웨일", "Naver 웨일"] {
            assert!(registered_name(whale, name));
        }
        for name in [
            "Whale",
            "Naver Whale Beta",
            "네이버 웨일온",
            "네이버 웨일 베타",
        ] {
            assert!(!registered_name(whale, name));
        }
        let record = || {
            Some(Registration {
                version: Some("5.41.429.7".into()),
            })
        };
        let missing = interpret(whale, WHALE_ID, "5.41.429.8".into(), NOT_FOUND, "");
        let unmatched = reconcile(missing, record());
        let offline = Availability::unavailable(whale, "WinGet 조회 실패");
        let fallback = whale_registration_status(offline.clone(), record());
        for item in [unmatched, fallback] {
            assert_eq!(item.installed.as_deref(), Some("5.41.429.7"));
            assert_eq!(item.state, State::Unknown);
            assert!(item.package.is_none());
            assert!(matches!(decide(Mode::Ensure, &item), Decision::Fail(_)));
        }
        let unavailable = whale_registration_status(offline, None);
        assert_eq!(unavailable.state, State::Unavailable);
        assert!(unavailable.installed.is_none());
        assert!(unavailable.note.contains("웨일 공식 다운로드"));
    }

    #[test]
    fn existing_exe_chrome_is_upgraded_in_place_only() {
        let catalog = dahagorae_core::utility::CATALOG
            .merged(br#"[{"id":"Google.Chrome","name":"Google Chrome"}]"#)
            .unwrap();
        let chrome = catalog.lookup("Google.Chrome").unwrap();
        let package = chrome.alternate.unwrap();
        let result = interpret(
            chrome,
            package,
            "159.0.2".into(),
            0,
            "Google Chrome Google.Chrome.EXE 159.0.1 159.0.2",
        );
        assert_eq!(result.id, chrome.id);
        assert_eq!(result.state, State::Update);
        assert_eq!(result.package.as_deref(), Some("Google.Chrome.EXE"));
        assert!(allowed_package(chrome, Action::Upgrade, package));
        assert!(!allowed_package(chrome, Action::Install, package));
        assert!(!allowed_package(
            chrome,
            Action::Upgrade,
            "Google.Chrome.Beta.EXE"
        ));
        assert!(!allowed_package(
            lookup("Git.Git").unwrap(),
            Action::Upgrade,
            package
        ));
    }
    #[test]
    fn unmatched_local_registrations_do_not_trigger_reinstalls() {
        let app = lookup("Kakao.KakaoTalk").unwrap();
        for name in ["카카오톡", "KakaoTalk"] {
            assert!(registered_name(app, name));
        }
        assert!(!registered_name(app, "카카오톡 백업 도구"));
        assert!(!registered_name(
            lookup("Bandisoft.Bandizip").unwrap(),
            "Bandizip Beta"
        ));
        let missing = interpret(app, &app.id, "26.0".into(), NOT_FOUND, "");
        let local = reconcile(
            missing.clone(),
            Some(Registration {
                version: Some("25.10".into()),
            }),
        );
        assert_eq!(local.state, State::Unknown);
        assert!(local.package.is_none());
        assert_eq!(local.installed.as_deref(), Some("25.10"));
        let tricky = reconcile(
            missing,
            Some(Registration {
                version: Some("other metadata".into()),
            }),
        );
        assert!(tricky.installed.is_none());
    }
    #[test]
    fn commands_do_not_relax_hash_or_expand_the_selection() {
        for action in [Action::Install, Action::Upgrade] {
            let args = install_args("Git.Git", action);
            assert_eq!(
                &args[1..6],
                ["--id", "Git.Git", "--exact", "--source", "winget"]
            );
            for bad in [
                "--all",
                "--force",
                "--ignore-security-hash",
                "--allow-reboot",
                "--version",
                "--override",
            ] {
                assert!(!args.contains(&bad));
            }
        }
    }
    #[tokio::test]
    #[ignore = "requires a registered Windows App Installer and network access"]
    async fn live_read_only() {
        let cli = Winget::connect(false).await.unwrap();
        for id in ["Git.Git", "CPUID.CPU-Z", "Bandisoft.Bandizip"] {
            let a = cli.inspect(lookup(id).unwrap()).await.unwrap();
            println!("{a:?}");
            assert!(a.latest.is_some());
        }
    }
}
