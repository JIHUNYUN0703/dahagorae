//! Small, local, single-use UAC broker. No command, path, registry key or JSON
//! received over this channel is ever interpreted by an elevated process.
use crate::{
    hardware::latest_restore_sequence,
    registry,
    system::{pc, system_dir, wide},
};
use dahagorae_core::{
    finish::{Point, Result, SettingsPort},
    settings::{Setting, Value},
};
use std::{
    ffi::OsString,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::PathBuf,
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::windows::named_pipe::{ClientOptions, NamedPipeServer, ServerOptions},
    runtime::{Builder, Runtime},
    time::timeout,
};
use windows::{
    Win32::{
        Foundation::{ERROR_SUCCESS, HANDLE, HLOCAL, LocalFree},
        Security::{
            Authorization::{
                ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
            },
            *,
        },
        Storage::FileSystem::SECURITY_IDENTIFICATION,
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoCreateGuid, CoInitializeEx, CoUninitialize},
            Pipes::{GetNamedPipeClientProcessId, GetNamedPipeServerProcessId},
            Restore::*,
            Threading::*,
        },
        UI::Shell::{
            SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
        },
    },
    core::{PWSTR, w},
};

const ERROR: &str = "관리자 승인이 취소되었거나 관리자 작업을 시작하지 못했습니다.";
const PIPE_ERROR: &str = "관리자 작업 연결을 확인하지 못했습니다.";
const POINT_ERROR: &str =
    "새 Windows 복원 지점을 확인할 수 없습니다. 시스템 보호 상태를 확인하세요.";
const POINT_ONLY: u8 = 1;
const BEGIN: u8 = 10;
const END: u8 = 11;
const QUIT: u8 = 13;
const READY: u8 = 14;
const FAILURE: u8 = 255;
const TIMEOUT: Duration = Duration::from_secs(240);
fn runtime() -> Result<Runtime> {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| PIPE_ERROR)
}
fn pipe_name(key: &str) -> String {
    format!(r"\\.\pipe\Dahagorae-v3-{key}")
}
fn owned(handle: HANDLE) -> Result<OwnedHandle> {
    if handle.is_invalid() {
        return Err(ERROR);
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(handle.0) })
}
fn raw(handle: &impl AsRawHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}

pub fn elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let Ok(handle) = owned(token) else {
            return false;
        };
        let mut elevation = TOKEN_ELEVATION::default();
        let mut len = 0;
        GetTokenInformation(
            raw(&handle),
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
        .is_ok()
            && elevation.TokenIsElevated != 0
    }
}
fn same_image(pid: u32) -> Result<OwnedHandle> {
    let handle = owned(
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
            .map_err(|_| PIPE_ERROR)?,
    )?;
    let mut path = vec![0u16; 32768];
    let mut len = path.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            raw(&handle),
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        )
    }
    .map_err(|_| PIPE_ERROR)?;
    let other = PathBuf::from(OsString::from_wide(&path[..len as usize]));
    if other != std::env::current_exe().map_err(|_| PIPE_ERROR)? {
        return Err(PIPE_ERROR);
    }
    Ok(handle)
}

fn create_server(key: &str) -> Result<NamedPipeServer> {
    unsafe {
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // Network denied, administrators only, one local pipe instance.
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            w!("D:P(D;;GA;;;NU)(A;;GRGW;;;BA)"),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
        .map_err(|_| PIPE_ERROR)?;
        let mut attrs = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: false.into(),
        };
        let pipe = ServerOptions::new()
            .first_pipe_instance(true)
            .reject_remote_clients(true)
            .max_instances(1)
            .create_with_security_attributes_raw(pipe_name(key), (&raw mut attrs).cast());
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        pipe.map_err(|_| PIPE_ERROR)
    }
}
fn launch(key: &str) -> Result<OwnedHandle> {
    let exe = wide(std::env::current_exe().map_err(|_| ERROR)?);
    let cwd = wide(system_dir()?);
    let args = wide(format!("--admin-worker {key} {}", std::process::id()));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: pc(&exe),
        lpDirectory: pc(&cwd),
        lpParameters: pc(&args),
        ..Default::default()
    };
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = ShellExecuteExW(&mut info);
        if initialized {
            CoUninitialize();
        }
        result.map_err(|_| ERROR)?;
    }
    owned(info.hProcess)
}
async fn write(pipe: &mut (impl AsyncWrite + Unpin), bytes: &[u8]) -> Result<()> {
    timeout(TIMEOUT, pipe.write_all(bytes))
        .await
        .map_err(|_| PIPE_ERROR)?
        .map_err(|_| PIPE_ERROR)
}
async fn read(pipe: &mut (impl AsyncRead + Unpin)) -> Result<u8> {
    timeout(TIMEOUT, pipe.read_u8())
        .await
        .map_err(|_| PIPE_ERROR)?
        .map_err(|_| PIPE_ERROR)
}
struct Session {
    pipe: NamedPipeServer,
    _child: OwnedHandle,
    rt: Runtime,
}
impl Session {
    fn open() -> Result<Self> {
        let rt = runtime()?;
        let id = unsafe { CoCreateGuid() }.map_err(|_| ERROR)?;
        let key = format!("{:032x}", id.to_u128());
        let mut pipe = {
            let _guard = rt.enter();
            create_server(&key)?
        };
        let child = launch(&key)?;
        let expected = unsafe { GetProcessId(raw(&child)) };
        rt.block_on(async {
            timeout(Duration::from_secs(20), pipe.connect())
                .await
                .map_err(|_| PIPE_ERROR)?
                .map_err(|_| PIPE_ERROR)?;
            let mut pid = 0;
            unsafe { GetNamedPipeClientProcessId(raw(&pipe), &mut pid) }.map_err(|_| PIPE_ERROR)?;
            if pid == 0 || pid != expected {
                return Err(PIPE_ERROR);
            }
            write(&mut pipe, &[POINT_ONLY]).await?;
            if read(&mut pipe).await? != READY {
                return Err(PIPE_ERROR);
            }
            Ok(())
        })?;
        Ok(Self {
            pipe,
            _child: child,
            rt,
        })
    }
    fn exchange(&mut self, bytes: &[u8]) -> Result<u8> {
        self.rt.block_on(async {
            write(&mut self.pipe, bytes).await?;
            read(&mut self.pipe).await
        })
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.pipe.try_write(&[QUIT]);
    }
}

/// Construct and use on a blocking thread. Only the restore point needs an elevated session.
#[derive(Default)]
pub struct WindowsSettings {
    admin: Option<Session>,
}
impl WindowsSettings {
    fn exchange(&mut self, bytes: &[u8]) -> Result<u8> {
        self.admin.as_mut().ok_or(PIPE_ERROR)?.exchange(bytes)
    }
}
impl SettingsPort for WindowsSettings {
    fn read(&self, s: &Setting) -> Value {
        registry::read(s)
    }
    fn open_admin(&mut self) -> Result<()> {
        self.admin = Some(Session::open()?);
        Ok(())
    }
    fn begin_point(&mut self) -> Result<Point> {
        match self.exchange(&[BEGIN])? {
            1 => Ok(Point::Created),
            2 => Ok(Point::Reused),
            _ => Err(POINT_ERROR),
        }
    }
    fn end_point(&mut self) -> Result<()> {
        if self.exchange(&[END])? == 1 {
            Ok(())
        } else {
            Err(POINT_ERROR)
        }
    }
    fn write(&mut self, s: &Setting, expected: &Value, target: &Value) -> Result<()> {
        registry::write(s.name, expected, target)
    }
    fn close_admin(&mut self) {
        self.admin = None;
    }
}

#[derive(Default)]
struct RestorePoint(i64);
impl RestorePoint {
    fn begin(&mut self) -> Result<u8> {
        let last = latest_restore_sequence().ok_or(POINT_ERROR)?;
        let mut description = [0u16; 256];
        let label = wide(concat!(
            "다하고래 v",
            env!("CARGO_PKG_VERSION"),
            " · Windows 설정 변경 전"
        ));
        description[..label.len()].copy_from_slice(&label);
        let request = RESTOREPOINTINFOW {
            dwEventType: BEGIN_SYSTEM_CHANGE,
            dwRestorePtType: MODIFY_SETTINGS,
            llSequenceNumber: 0,
            szDescription: description,
        };
        let mut status = STATEMGRSTATUS::default();
        let ok = unsafe { SRSetRestorePointW(&request, &mut status) }.as_bool();
        let code = status.nStatus;
        if !ok || code != ERROR_SUCCESS || status.llSequenceNumber <= 0 {
            return Err(POINT_ERROR);
        }
        self.0 = status.llSequenceNumber;
        Ok(if self.0 > last { 1 } else { 2 })
    }
    fn end(&mut self) -> bool {
        if self.0 <= 0 {
            return true;
        }
        let request = RESTOREPOINTINFOW {
            dwEventType: END_SYSTEM_CHANGE,
            dwRestorePtType: MODIFY_SETTINGS,
            llSequenceNumber: std::mem::take(&mut self.0),
            ..Default::default()
        };
        let mut status = STATEMGRSTATUS::default();
        let ok = unsafe { SRSetRestorePointW(&request, &mut status) }.as_bool();
        let code = status.nStatus;
        ok && code == ERROR_SUCCESS
    }
}
impl Drop for RestorePoint {
    fn drop(&mut self) {
        self.end();
    }
}

async fn serve(key: &str, parent: u32) -> Result<()> {
    let mut pipe = ClientOptions::new()
        .security_qos_flags(SECURITY_IDENTIFICATION.0)
        .open(pipe_name(key))
        .map_err(|_| PIPE_ERROR)?;
    let mut pid = 0;
    unsafe { GetNamedPipeServerProcessId(raw(&pipe), &mut pid) }.map_err(|_| PIPE_ERROR)?;
    if pid != parent {
        return Err(PIPE_ERROR);
    }
    let _parent = same_image(pid)?;
    if read(&mut pipe).await? != POINT_ONLY {
        return Err(PIPE_ERROR);
    }
    let mut started = false;
    let mut finished = false;
    let mut point = RestorePoint::default();
    write(&mut pipe, &[READY]).await?;
    loop {
        let answer = match read(&mut pipe).await? {
            QUIT => return Ok(()),
            BEGIN if !started => {
                started = true;
                point.begin().unwrap_or(FAILURE)
            }
            END if started && !finished => {
                finished = true;
                if point.end() { 1 } else { FAILURE }
            }
            _ => return Err(PIPE_ERROR),
        };
        write(&mut pipe, &[answer]).await?;
    }
}
/// Only the exact internal invocation may start a worker. Failure never falls
/// through to the webview, and no unrelated command-line arguments are run.
pub fn admin_worker(args: &[String]) -> i32 {
    let [flag, key, pid] = args else {
        return 2;
    };
    if flag != "--admin-worker"
        || key.len() != 32
        || !key.bytes().all(|b| b.is_ascii_hexdigit())
        || !elevated()
    {
        return 2;
    }
    let Ok(parent) = pid.parse::<u32>() else {
        return 2;
    };
    if parent == 0 || parent == std::process::id() {
        return 2;
    }
    if runtime()
        .and_then(|rt| rt.block_on(serve(key, parent)))
        .is_ok()
    {
        0
    } else {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worker_rejects_bad_arguments() {
        assert_eq!(admin_worker(&[]), 2);
        assert_eq!(
            admin_worker(&["--admin-worker".into(), "../../a".into(), "42".into()]),
            2
        );
    }
    // Run the actual wire protocol with a same-process test server. No UAC
    // elevation or restore point creation occurs in these tests.
    #[tokio::test]
    async fn broker_handshake_rejects_unrequested_operations() {
        for (rights, command, graceful) in [
            (POINT_ONLY, 12, false), // retired write opcode
            (POINT_ONLY, END, false),
            (2, QUIT, false),
            (3, QUIT, false),
            (POINT_ONLY, QUIT, true),
        ] {
            let key = format!("{:032x}", unsafe { CoCreateGuid() }.unwrap().to_u128());
            let mut pipe = ServerOptions::new()
                .first_pipe_instance(true)
                .reject_remote_clients(true)
                .max_instances(1)
                .create(pipe_name(&key))
                .unwrap();
            let client = serve(&key, std::process::id());
            let server = async {
                pipe.connect().await.unwrap();
                write(&mut pipe, &[rights]).await.unwrap();
                if rights != POINT_ONLY {
                    assert!(read(&mut pipe).await.is_err());
                    return;
                }
                assert_eq!(read(&mut pipe).await.unwrap(), READY);
                write(&mut pipe, &[command]).await.unwrap();
            };
            let (r, _) = timeout(Duration::from_secs(5), async {
                tokio::join!(client, server)
            })
            .await
            .unwrap();
            assert_eq!(r.is_ok(), graceful);
        }
    }
    #[tokio::test]
    async fn admin_io_runtime_can_run_from_a_blocking_worker() {
        tokio::task::spawn_blocking(|| {
            let rt = runtime().unwrap();
            rt.block_on(async {
                let key = format!("{:032x}", unsafe { CoCreateGuid() }.unwrap().to_u128());
                let _pipe = create_server(&key).unwrap();
                tokio::task::yield_now().await;
            });
        })
        .await
        .unwrap();
    }
    #[test]
    fn restricted_pipe_can_be_created_without_elevation() {
        let key = format!("{:032x}", unsafe { CoCreateGuid() }.unwrap().to_u128());
        let rt = runtime().unwrap();
        let _guard = rt.enter();
        let _pipe = create_server(&key).unwrap();
        assert!(create_server(&key).is_err());
    }
}
