mod bandisoft;
mod diagnostics;
use crate::{
    installer::{self, PENDING_RESTART},
    registry::{self, Registration},
    system::system_dir,
    utilities::InstallerGuard,
};
use dahagorae_core::{
    catalog::WHALE_ID,
    utility::{Action, App, Availability, InstallProgress, InstallResult, InstallerReceipt, State},
};
use diagnostics::Output;
use std::{
    cmp::Ordering as VersionOrder,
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
const ALREADY_INSTALLED: u32 = 0x8a15010d;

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

pub(crate) fn valid_version(s: &str) -> bool {
    s.len() <= 64
        && s.bytes().any(|b| b.is_ascii_digit())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
        // A broken numeric field must not fall through as an opaque release
        // name. Keep named segments such as "2.51.0.windows.1" and "rc.1".
        && s.split('.').all(|part| part.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric))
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
// Only order dotted decimal versions. Opaque versions can still match exactly.
pub(crate) fn version_order(a: &str, b: &str) -> Option<VersionOrder> {
    if a == b {
        return Some(VersionOrder::Equal);
    }
    fn components(s: &str) -> Option<Vec<u64>> {
        if !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return None;
        }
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
    Some(components(a)?.cmp(&components(b)?))
}
fn equivalent(a: &str, b: &str) -> bool {
    version_order(a, b) == Some(VersionOrder::Equal)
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
        // A second row ending at the ID is still ambiguous.
        Some((cells.get(idx + 1).copied(), cells.get(idx + 2).copied()))
    });
    let Some((Some(current), candidate)) = matches.next() else {
        return a;
    };
    if matches.next().is_some() || !valid_version(current) {
        return a;
    }
    a.installed = Some(current.into());
    let catalog_order = version_order(current, &latest);
    // The available column may be empty, leaving only the source name.
    // Never treat an equal or lower numeric offer as an upgrade.
    if let Some(available) = candidate.filter(|s| !s.eq_ignore_ascii_case("winget")) {
        if !valid_version(available) {
            return a;
        }
        match version_order(current, available) {
            Some(VersionOrder::Equal | VersionOrder::Greater) => {}
            None if available != latest => return a,
            _ => {
                a.state = State::Update;
                a.latest = Some(available.into());
                a.note = "이 PC에 제공되는 업데이트가 있습니다.".into();
                return a;
            }
        }
    }
    if catalog_order == Some(VersionOrder::Equal) {
        a.state = State::Current;
        a.note = "WinGet 최신 버전과 일치합니다.".into();
    } else if catalog_order == Some(VersionOrder::Greater) {
        a.state = State::Installed;
        a.note = format!(
            "설치된 버전이 WinGet 등록 버전({latest})보다 최신입니다. 업데이트를 생략합니다."
        );
    } else {
        a.note = "버전이 다르지만 WinGet에서 적용 가능한 업데이트를 제공하지 않습니다.".into();
    }
    a
}

pub(crate) fn registered_name(app: &App, name: &str) -> bool {
    if app.name.eq_ignore_ascii_case(name) {
        return true;
    }
    let lower = name.to_lowercase();
    let name = lower.as_str();
    let versioned = |prefix| {
        name == prefix
            || name
                .strip_prefix(prefix)
                .and_then(|s| s.strip_prefix(' '))
                .is_some_and(|s| {
                    let mut parts = s.split_whitespace();
                    let Some(version) = parts.next() else {
                        return false;
                    };
                    version.as_bytes().first().is_some_and(u8::is_ascii_digit)
                        && valid_version(version)
                        && matches!(
                            parts.next(),
                            None | Some(
                                "x64"
                                    | "x86"
                                    | "(x64)"
                                    | "(x86)"
                                    | "64-bit"
                                    | "32-bit"
                                    | "(64-bit)"
                                    | "(32-bit)"
                            )
                        )
                        && parts.next().is_none()
                })
    };
    match app.id.as_str() {
        "Kakao.KakaoTalk" => matches!(name, "kakaotalk" | "kakao talk" | "카카오톡 pc"),
        "Bandisoft.Bandizip" => name == "bandizip",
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
        "CPUID.CPU-Z" => versioned("cpuid cpu-z"),
        "TechPowerUp.GPU-Z" => versioned("techpowerup gpu-z"),
        // The Free installer may append its version. A simple prefix would also match PRO.
        "CPUID.HWMonitor" => {
            let name = name.strip_prefix("cpuid ").unwrap_or(name);
            matches!(name, "hwmonitor" | "hwmonitor free")
                || name.strip_prefix("hwmonitor ").is_some_and(|version| {
                    version
                        .split('.')
                        .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
                })
        }
        "CrystalDewWorld.CrystalDiskInfo" => versioned("crystaldiskinfo"),
        "CrystalDewWorld.CrystalDiskMark" => versioned("crystaldiskmark"),
        "Microsoft.VisualStudioCode" => matches!(
            name,
            "microsoft visual studio code" | "microsoft visual studio code (user)"
        ),
        "Git.Git" => name != "git version" && versioned("git version"),
        "Microsoft.OneDrive" => name == "microsoft onedrive",
        _ => false,
    }
}

fn reconcile(
    mut item: Availability,
    record: Result<Option<Registration>, &'static str>,
) -> Availability {
    let record = match record {
        Ok(record) => record,
        Err(note) => {
            item.state = State::Unknown;
            item.package = None;
            item.installed = None;
            item.note = note.into();
            return item;
        }
    };
    if item.state == State::Missing
        && let Some(record) = record
    {
        item.installed = record.version.filter(|v| valid_version(v));
        item.package = None;
        // A custom display name is user-provided, not proof of package identity.
        if dahagorae_core::utility::lookup(&item.id).is_some() {
            item.state = State::Unlinked;
            item.note = "Windows에 설치되어 있습니다. WinGet에서 동일한 패키지를 확인하지 못해 업데이트를 생략합니다. 앱 자체 업데이트를 확인하거나 전체 버전을 다시 조회하세요.".into();
        } else {
            item.state = State::Unknown;
            item.note = "같은 이름의 Windows 등록이 있어 중복 설치를 보류합니다. 앱과 버전을 직접 확인하세요.".into();
        }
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
    #[cfg(test)]
    fixture: Option<Arc<install_tests::Fixture>>,
}
impl Winget {
    pub async fn connect(refresh: bool) -> Result<Self, String> {
        let cli = Self {
            exe: locate().ok_or(UNAVAILABLE)?,
            cwd: system_dir()?,
            #[cfg(test)]
            fixture: None,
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
        #[cfg(test)]
        if let Some(fixture) = &self.fixture {
            return Ok(fixture.output(args));
        }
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
        self.inspect_selected(app, None).await
    }

    // Discovery can try an alternate ID. Verification must stay on the ID
    // we actually ran, with the same Windows registration checks.
    async fn inspect_selected(
        &self,
        app: &App,
        selected: Option<&str>,
    ) -> Result<Availability, String> {
        let primary = self
            .inspect_package(app, selected.unwrap_or(&app.id))
            .await?;
        // A stale uninstall entry can still have a matching WinGet ID.
        // Check named built-ins before accepting an upgrade or a verification.
        // Custom display names are not authoritative for a linked package.
        if primary.state == State::Missing {
            if selected.is_none()
                && let Some(id) = app.alternate
            {
                let alternate = self.inspect_package(app, id).await?;
                if alternate.state != State::Missing {
                    return Ok(alternate);
                }
            }
        } else if primary.state == State::Unknown
            || dahagorae_core::utility::lookup(&app.id).is_none()
        {
            return Ok(primary);
        }
        let check = app.clone();
        #[cfg(test)]
        let fixture = self.fixture.clone();
        let local = tokio::task::spawn_blocking(move || {
            #[cfg(test)]
            if let Some(fixture) = fixture {
                return fixture.registration(&check);
            }
            registry::registered_app(|name| registered_name(&check, name))
        })
        .await
        .map_err(|_| "Windows 설치 목록 확인 중 오류가 발생했습니다.")?;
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
        ticket: crate::recovery::Ticket,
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
        let Some(guard) = InstallerGuard::acquire() else {
            return Stop("다른 설치가 끝나지 않았습니다.".into());
        };
        let mut cmd = self.command(&install_args(id, action));
        // Let the installer finish even if a long-running job exceeds the UI
        // deadline. Retain the install lock and don't run subsequent jobs.
        let stopped = cancel.clone();
        let receipt = InstallerReceipt::default();
        let exit = receipt.clone();
        #[cfg(test)]
        let fixture = self.fixture.clone();
        let wait = tokio::spawn(async move {
            if stopped.load(Ordering::Acquire) {
                return None;
            }
            let result = async {
                #[cfg(test)]
                if let Some(fixture) = fixture {
                    return Ok(fixture.install(&cmd));
                }
                diagnostics::run_installer(&mut cmd, |pid| ticket.started(pid)).await
            }
            .await;
            if let Ok(output) = &result {
                ticket.exited(installer::record_exit(&exit, output.code));
            }
            Some((result, (guard, ticket)))
        });
        let (output, guard) = match InstallerGuard::wait(wait, &cancel, receipt).await {
            Ok(Some((Ok(output), guard))) => (output, guard),
            Ok(None) => return Cancelled,
            Err(error) => return error.into(),
            Ok(Some((Err(diagnostics::ProcessError::Launch(error)), _))) => {
                let code = error.raw_os_error().unwrap_or_default() as u32;
                return installer::failure(code, diagnostics::launch_error(error));
            }
            Ok(Some((Err(diagnostics::ProcessError::Wait(error)), _))) => {
                return Stop(format!(
                    "WinGet 종료를 확인하지 못했습니다. 설치 창을 확인하세요.\n{error}"
                ));
            }
        };
        let code = output.code;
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
        after_exit(code, self.inspect_selected(app, Some(id)).await)
    }
}

fn after_exit(code: u32, after: Result<Availability, String>) -> InstallResult {
    let restart = matches!(code, PENDING_RESTART | 3010);
    let detail = match after {
        Ok(a)
            if a.state == State::Current
                && a.installed
                    .as_deref()
                    .zip(a.latest.as_deref())
                    .is_some_and(|(installed, latest)| equivalent(installed, latest)) =>
        {
            return if matches!(code, NOT_APPLICABLE | ALREADY_INSTALLED) {
                InstallResult::AlreadyCurrent(a)
            } else {
                InstallResult::Verified(a, restart)
            };
        }
        Ok(a) => a.note,
        Err(error) => error,
    };
    let hint = if restart {
        "재부팅 후 설치 상태를 다시 확인하세요."
    } else if code == ALREADY_INSTALLED {
        "다른 버전이 설치되어 있을 수 있습니다. 설치 목록과 버전을 확인하세요."
    } else if code == NOT_APPLICABLE {
        "적용할 업데이트가 없습니다. 버전을 다시 확인하세요."
    } else {
        "설치 후 새 버전을 확인하지 못했습니다. 전체 버전 확인을 다시 실행하세요."
    };
    let mut message = format!("{hint}\nWinGet 종료 코드 0x{code:08X} ({})", code as i32);
    if !detail.is_empty() {
        message.push('\n');
        message.push_str(&detail);
    }
    installer::unverified(message, restart)
}

fn install_failure(output: &Output, action: Action) -> Option<InstallResult> {
    if matches!(
        output.code,
        0 | NOT_APPLICABLE | ALREADY_INSTALLED | PENDING_RESTART | 3010
    ) {
        return None;
    }
    let message = output.failure(match action {
        Action::Install => "설치",
        Action::Upgrade => "업데이트",
    });
    Some(installer::failure(output.code, message))
}

#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod registration_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use dahagorae_core::utility::{Mode, Phase, Queue, Restart, UtilityPort, lookup};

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
        for code in [0, NOT_APPLICABLE, ALREADY_INSTALLED, PENDING_RESTART, 3010] {
            assert!(result(code).is_none());
        }
        for code in [0x8a15010b, 1641] {
            assert!(
                matches!(result(code), Some(InstallResult::Reboot(Restart::Initiated, s)) if s.contains("종료 코드") && s.contains(&format!("0x{code:08X}")))
            );
        }
        assert!(
            matches!(result(0x8a15010a), Some(InstallResult::Reboot(Restart::BeforeInstall, s)) if s.contains("0x8A15010A"))
        );
        for code in [0x800704c7, 0x80070005, 0x8a150019, 1223, 740] {
            assert!(
                matches!(result(code), Some(InstallResult::Denied(s)) if s.contains(&format!("0x{code:08X}")))
            );
        }
        for code in [0x8a15010c, 1602, 0x80070642] {
            assert!(
                matches!(result(code), Some(InstallResult::Dismissed(s)) if s.contains(&format!("0x{code:08X}")))
            );
        }
        for code in [0x8a150014, 0x8a150008, 123] {
            assert!(
                matches!(result(code), Some(InstallResult::Failed(s)) if s.contains(&format!("0x{code:08X}")))
            );
        }
    }

    #[test]
    fn existing_install_and_reboot_signals_require_a_verified_current_version() {
        let id = "Bandisoft.Bandizip";
        let current = interpret(
            lookup(id).unwrap(),
            id,
            "8.02".into(),
            0,
            "Bandizip Bandisoft.Bandizip 8.02",
        );
        for code in [0, NOT_APPLICABLE, ALREADY_INSTALLED, PENDING_RESTART, 3010] {
            let reboot = matches!(code, PENDING_RESTART | 3010);
            let checked = after_exit(code, Ok(current.clone()));
            if matches!(code, NOT_APPLICABLE | ALREADY_INSTALLED) {
                assert!(matches!(checked, InstallResult::AlreadyCurrent(_)));
            } else {
                assert!(matches!(checked, InstallResult::Verified(_, flag) if flag == reboot));
            }
            for fresh in [
                Ok(Availability {
                    installed: None,
                    ..current.clone()
                }),
                Ok(Availability {
                    installed: Some("8.01".into()),
                    ..current.clone()
                }),
                Ok(Availability {
                    state: State::Unknown,
                    ..current.clone()
                }),
                Err("재조회 실패".into()),
            ] {
                let result = after_exit(code, fresh);
                if reboot {
                    assert!(
                        matches!(result, InstallResult::Reboot(Restart::PendingVerification, s) if s.contains("재부팅") && s.contains("종료 코드"))
                    );
                } else {
                    assert!(
                        matches!(result, InstallResult::Unconfirmed(s) if s.contains("종료 코드"))
                    );
                }
            }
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
                if app.id == "Bandisoft.Bandizip" {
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
                        "5.41.429.8".into(),
                        0,
                        "Whale NAVER.Whale 5.41.429.8",
                    ),
                    false,
                )
            }
        }
        let ids = ["Bandisoft.Bandizip", WHALE_ID].map(str::to_owned);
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
        let package = "Bandisoft.Bandizip";
        for (version, display) in [("8.02", "Bandizip"), ("8.03", "반디집")] {
            let app = lookup(package).unwrap();
            assert!(registered_name(app, display));
            assert!(!registered_name(app, "BandiView"));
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

    #[test]
    fn numeric_installs_ahead_of_winget_are_not_upgrade_targets() {
        let id = "Bandisoft.Bandizip";
        let app = lookup(id).unwrap();
        let check = |latest: &str, cells: &str| {
            interpret(app, id, latest.into(), 0, &format!("Bandizip {id} {cells}"))
        };
        for (latest, cells) in [
            ("8.02", "8.03"),
            ("8.02", "8.03 winget"),
            ("8.02", "8.03 8.02 winget"),
            ("8.9", "8.10.0"),
            ("8.02.0", "8.2.1"),
            ("7.99", "8.0"),
        ] {
            let status = check(latest, cells);
            assert_eq!(status.state, State::Installed, "{cells} / {latest}");
            assert_eq!(status.installed.as_deref(), cells.split_whitespace().next());
            assert_eq!(status.latest.as_deref(), Some(latest));
            assert!(status.note.contains("최신") && status.note.contains("생략"));
        }
        assert_eq!(check("8.02", "8.2.0").state, State::Current);
        assert_eq!(check("8.10", "8.9 8.10 winget").state, State::Update);
        // A real offer can be newer than the preceding catalog snapshot.
        let fresh = check("8.02", "8.03 8.04 winget");
        assert_eq!(fresh.state, State::Update);
        assert_eq!(fresh.latest.as_deref(), Some("8.04"));
        assert_eq!(check("8.02", "8.03 8.04-rc winget").state, State::Unknown);
        assert_eq!(check("8.04", "8.03 8.02 winget").state, State::Unknown);
        assert_eq!(check("8.04", "8.03 winget").state, State::Unknown);
        for cells in [
            "8.03-beta",
            "8.03 Preview",
            "8..03",
            "8.+3",
            "8.03+1",
            "18446744073709551616.1",
        ] {
            assert_eq!(check("8.02", cells).state, State::Unknown, "{cells}");
        }
        assert_eq!(check("8.02-rc", "8.03").state, State::Unknown);
        // The preflight skip must not relax post-install verification.
        for code in [0, NOT_APPLICABLE, ALREADY_INSTALLED] {
            assert!(matches!(
                after_exit(code, Ok(check("8.02", "8.03"))),
                InstallResult::Unconfirmed(_)
            ));
        }
    }

    #[tokio::test]
    async fn newer_bandizip_is_skipped_without_failure_retry_or_install() {
        struct Batch;
        impl UtilityPort for Batch {
            async fn inspect(&self, app: &App) -> Availability {
                if app.id == "Bandisoft.Bandizip" {
                    let latest = latest_version(
                        "반디집 [Bandisoft.Bandizip]\n버전\n----\n8.02\n8.01",
                        &app.id,
                    )
                    .unwrap();
                    return interpret(
                        app,
                        &app.id,
                        latest,
                        0,
                        "반디집 Bandisoft.Bandizip 8.03 winget",
                    );
                }
                interpret(app, &app.id, "2".into(), NOT_FOUND, "")
            }

            async fn install(
                &self,
                app: &App,
                action: Action,
                _: &Availability,
                _: &mut InstallProgress<'_>,
            ) -> InstallResult {
                assert_ne!(app.id, "Bandisoft.Bandizip");
                assert_eq!(action, Action::Install);
                InstallResult::Verified(
                    interpret(app, &app.id, "2".into(), 0, &format!("{} 2", app.id)),
                    false,
                )
            }
        }
        let ids = [
            "Bandisoft.Bandizip",
            "CPUID.CPU-Z",
            "TechPowerUp.GPU-Z",
            "CPUID.HWMonitor",
        ]
        .map(str::to_owned);
        for (mode, targets) in [(Mode::Ensure, &ids[..]), (Mode::Updates, &ids[..1])] {
            let mut queue = Queue::new(targets, mode).unwrap();
            queue.run(&Batch, || false, |_| {}).await;
            let zip = &queue.jobs[0];
            assert_eq!(zip.phase, Phase::Skipped);
            assert_eq!(zip.version.as_ref().unwrap().state, State::Installed);
            assert!(zip.message.contains("생략"));
            assert!(queue.log.iter().any(|row| row.id == zip.id
                && row.phase == Phase::Skipped
                && row.message == zip.message));
            assert!(queue.jobs[1..].iter().all(|j| j.phase == Phase::Succeeded));
            assert_eq!(queue.done, targets.len());
            assert!(queue.retry_ids().is_empty());
            assert!(queue.blocked_ids.is_empty());
            assert!(!queue.stopping && !queue.reboot_required);
        }
    }

    #[test]
    fn interpret_ignores_trailing_zero_equivalent_available_version() {
        let app = lookup("Bandisoft.Bandizip").unwrap();
        let status = interpret(
            app,
            "Bandisoft.Bandizip",
            "8.02".into(),
            0,
            "Bandizip Bandisoft.Bandizip 7.30.0 7.30 winget",
        );
        assert_eq!(status.state, State::Unknown);
    }

    #[tokio::test]
    #[ignore = "Read-only WinGet check and temporary download of Bandizip x64. No installer is launched."]
    async fn live_bandisoft_download_only() {
        let cli = Winget::connect(false).await.unwrap();
        let id = "Bandisoft.Bandizip";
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
            diagnostics::run_installer(command.kill_on_drop(true), |_| {}),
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
            let Some(InstallResult::Failed(message)) = install_failure(&output, Action::Install)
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
                crate::signature::verified_version(&path, "Bandisoft International Inc.").unwrap();
            assert!(equivalent(
                &version,
                &numbers.map(|n| n.to_string()).join(".")
            ));
            println!("WinGet hash verified, Authenticode publisher and version verified");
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
        assert_eq!(check(0, "Git Git.Git 27.00"), State::Installed);
        assert_eq!(check(0, "Git Git.Git 27.00-beta"), State::Unknown);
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
        let unmatched = reconcile(missing, Ok(record()));
        let offline = Availability::unavailable(whale, "WinGet 조회 실패");
        let fallback = whale_registration_status(offline.clone(), record());
        assert_eq!(unmatched.state, State::Unlinked);
        assert!(matches!(
            decide(Mode::Ensure, &unmatched),
            Decision::UpdateCheck(_)
        ));
        assert_eq!(fallback.state, State::Unavailable);
        assert!(matches!(decide(Mode::Ensure, &fallback), Decision::Fail(_)));
        for item in [unmatched, fallback] {
            assert_eq!(item.installed.as_deref(), Some("5.41.429.7"));
            assert!(item.package.is_none());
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
            Ok(Some(Registration {
                version: Some("25.10".into()),
            })),
        );
        assert_eq!(local.state, State::Unlinked);
        assert!(local.package.is_none());
        assert_eq!(local.installed.as_deref(), Some("25.10"));
        let tricky = reconcile(
            missing,
            Ok(Some(Registration {
                version: Some("other metadata".into()),
            })),
        );
        assert!(tricky.installed.is_none());
    }
    #[test]
    fn hwmonitor_free_never_matches_pro_and_keeps_exact_winget_actions() {
        let app = lookup("CPUID.HWMonitor").unwrap();
        for name in [
            "CPUID HWMonitor",
            "CPUID HWMonitor 1.68",
            "HWMonitor",
            "HWMonitor Free",
        ] {
            assert!(registered_name(app, name), "{name}");
        }
        for name in [
            "CPUID HWMonitor PRO",
            "CPUID HWMonitorPro 1.68",
            "HWMonitor Pro",
            "HWMonitor PRO 1.6",
            "HWiNFO64",
        ] {
            assert!(!registered_name(app, name), "{name}");
        }
        assert_eq!(
            latest_version(
                "CPUID HWMonitor [CPUID.HWMonitor]\nVersion\n---\n1.68",
                &app.id
            )
            .as_deref(),
            Some("1.68")
        );
        for (row, state) in [
            (
                "CPUID HWMonitor CPUID.HWMonitor 1.68 winget",
                State::Current,
            ),
            (
                "CPUID HWMonitor CPUID.HWMonitor 1.67 1.68 winget",
                State::Update,
            ),
            (
                "CPUID HWMonitor PRO CPUID.HWMonitorPro 1.68 winget",
                State::Unknown,
            ),
        ] {
            assert_eq!(interpret(app, &app.id, "1.68".into(), 0, row).state, state);
        }
        for action in [Action::Install, Action::Upgrade] {
            assert!(!allowed_package(app, action, "CPUID.HWMonitorPro"));
            let args = install_args(&app.id, action);
            assert_eq!(
                &args[1..6],
                ["--id", "CPUID.HWMonitor", "--exact", "--source", "winget"]
            );
            for flag in [
                "--silent",
                "--accept-package-agreements",
                "--accept-source-agreements",
                "--disable-interactivity",
            ] {
                assert!(args.contains(&flag));
            }
        }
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
