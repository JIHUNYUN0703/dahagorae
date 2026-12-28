//! WinGet writes some errors (including installer hash failures) to stdout.
//! Keep diagnostic text in this session only. It is never a command or URL.
use std::{io, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
    time::timeout,
};

pub(super) const HASH_MISMATCH: u32 = 0x8a150011;

// Microsoft winget-cli, doc/windows/package-manager/winget/returnCodes.md.
// A child may also return a Windows error directly or as an HRESULT.
pub(super) fn hint(code: u32) -> Option<&'static str> {
    Some(match code {
        0x8a150002 | 0x8a150059 => "앱 설치 관리자에서 지원하지 않는 명령 옵션입니다.",
        0x8a150006 | 0x8a150049 => "설치 프로그램을 실행하지 못했습니다. 아래 오류를 확인하세요.",
        HASH_MISMATCH => "설치 파일의 SHA-256이 WinGet 목록과 달라 실행을 차단했습니다.",
        0x8a15002d => "설치 파일이 보안 검사를 통과하지 못했습니다.",
        0x8a15002e | 0x8a150086 => "받은 설치 파일의 크기가 예상과 다릅니다. 다시 시도하세요.",
        0x8a150008
        | 0x8a150107
        | 0x80072ee2
        | 0x80072ee7
        | 0x80072efd
        | 0x80072efe
        | 0x80190190..=0x80190257 => {
            "다운로드 또는 네트워크 오류입니다. 연결과 배포처를 확인하세요."
        }
        0x80072f8f => "보안 연결에 실패했습니다. 시스템 시간과 인증서를 확인하세요.",
        0x8a15010f | 0x80070659 | 1625 => "조직의 정책으로 설치가 차단됐습니다.",
        super::NOT_FOUND | 0x8a150017 | 0x8a15004d => {
            "지정한 패키지나 버전을 찾지 못했습니다. 목록을 갱신하세요."
        }
        0x8a15000f | 0x8a150012 | 0x8a150015 | 0x8a150045 | 0x8a15004b => {
            "WinGet 원본을 열 수 없습니다. 앱 설치 관리자와 네트워크를 확인하세요."
        }
        0x8a150010 | 0x8a150113 => "이 PC에 맞는 설치 프로그램이 없습니다.",
        0x8a150101 | 0x8a150103 | 0x8a150111 => "사용 중인 앱을 닫고 다시 시도하세요.",
        0x8a150102 | 1618 => "다른 설치가 끝난 뒤 다시 시도하세요.",
        0x8a150105 | 0x80070070 | 112 => "디스크 공간이 부족합니다.",
        0x8a150104 | 0x8a150110 => "먼저 설치해야 할 구성 요소를 확인하세요.",
        _ => return crate::installer::advice(code),
    })
}

pub(super) fn launch_error(error: io::Error) -> String {
    // There is no process exit code when Windows rejects CreateProcess.
    let mut message = format!("WinGet 실행 실패 · {error}");
    if let Some(advice) = error.raw_os_error().and_then(|code| hint(code as u32)) {
        message.push('\n');
        message.push_str(advice);
    }
    message
}

fn meaningful(line: &str) -> Option<String> {
    // CR progress updates, spinner frames, ANSI colours and cursor controls
    // must not hide the preceding error or become part of a copied message.
    let mut text = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.next_if_eq(&'[').is_some() {
            chars.find(|v| ('@'..='~').contains(v));
        } else if c == '\t' {
            text.push(' ');
        } else if !c.is_control()
            && !matches!(c, '\u{feff}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            text.push(c);
        }
    }
    let text = text.trim();
    if !text.chars().any(char::is_alphanumeric)
        || text.contains(['█', '▒', '░', '▓'])
        || (text.ends_with('%') && !text.chars().any(char::is_alphabetic))
        || (text.contains('/')
            && text.split_whitespace().all(|s| {
                matches!(s, "/" | "B" | "KB" | "MB" | "GB")
                    || s.chars()
                        .all(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
            }))
    {
        return None;
    }
    let mut chars = text.chars();
    let mut line: String = chars.by_ref().take(400).collect();
    if chars.next().is_some() {
        line.push('…');
    }
    Some(line)
}

#[derive(Debug)]
pub(super) struct Output {
    pub code: u32,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    pub fn failure(&self, operation: &str) -> String {
        let code = self.code;
        let summary = format!(
            "WinGet {operation} · 종료 코드 0x{code:08X} ({})",
            code as i32
        );
        let mut message = if let Some(advice) = hint(code) {
            format!("{advice}\n{summary}")
        } else {
            summary
        };
        let last = |s: &str| s.rsplit(['\r', '\n']).find_map(meaningful);
        let stderr = last(&self.stderr);
        let stdout = last(&self.stdout);
        if stderr.is_none() && stdout.is_none() {
            message.push_str("\nWinGet이 별도 오류 문구를 반환하지 않았습니다.");
        }
        if let Some(line) = &stderr {
            message.push_str(&format!("\nstderr · {line}"));
        }
        if stdout != stderr
            && let Some(line) = stdout
        {
            message.push_str(&format!("\nstdout · {line}"));
        }
        message
    }
}

// Installer output can run for 30 minutes. Drain both pipes concurrently,
// retaining just one bounded line per pipe, including an unterminated final line.
async fn drain(mut pipe: impl AsyncRead + Unpin, last: &mut String) {
    const MAX_LINE: usize = 4096;
    let mut pending = Vec::new();
    let mut chunk = [0_u8; MAX_LINE];
    loop {
        let count = pipe.read(&mut chunk).await.unwrap_or(0);
        for part in chunk[..count].split_inclusive(|b| matches!(b, b'\r' | b'\n')) {
            let overflow = (pending.len() + part.len()).saturating_sub(MAX_LINE);
            pending.drain(..overflow);
            pending.extend_from_slice(part);
            if matches!(part.last(), Some(b'\n' | b'\r')) {
                if let Some(line) = meaningful(&String::from_utf8_lossy(&pending)) {
                    *last = line;
                }
                pending.clear();
            }
        }
        if count == 0 {
            if let Some(line) = meaningful(&String::from_utf8_lossy(&pending)) {
                *last = line;
            }
            return;
        }
    }
}

#[derive(Debug)]
pub(super) enum ProcessError {
    Launch(io::Error),
    Wait(io::Error),
}

pub(super) async fn run_installer(
    command: &mut Command,
    started: impl FnOnce(u32),
) -> Result<Output, ProcessError> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(ProcessError::Launch)?;
    if let Some(pid) = child.id() {
        started(pid);
    }
    let out = child
        .stdout
        .take()
        .ok_or_else(|| ProcessError::Wait(io::Error::other("stdout")))?;
    let err = child
        .stderr
        .take()
        .ok_or_else(|| ProcessError::Wait(io::Error::other("stderr")))?;
    let mut stdout = String::new();
    let mut stderr = String::new();
    let status = {
        let read = async {
            tokio::join!(drain(out, &mut stdout), drain(err, &mut stderr));
        };
        tokio::pin!(read);
        tokio::select! {
            () = &mut read => child.wait().await.map_err(ProcessError::Wait)?,
            status = child.wait() => {
                // A launched application may have inherited a pipe handle.
                // Do not block the queue on that application's lifetime.
                let _ = timeout(Duration::from_secs(1), read).await;
                status.map_err(ProcessError::Wait)?
            }
        }
    };
    Ok(Output {
        code: status.code().unwrap_or(-1) as u32,
        stdout,
        stderr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    #[test]
    fn distinguishes_an_empty_diagnostic_from_a_launch_refusal() {
        let empty = Output {
            code: 42,
            stdout: "  -\r\n".into(),
            stderr: String::new(),
        };
        let message = empty.failure("설치 실패");
        assert!(message.contains("종료 코드 0x0000002A (42)"));
        assert!(message.contains("별도 오류 문구"));
        let denied = launch_error(io::Error::from_raw_os_error(5));
        assert!(denied.contains("권한"));
        assert!(!denied.contains("종료 코드"));
    }

    #[test]
    fn shows_real_bandiview_error_and_ignores_spinner_and_empty_stderr() {
        let result = Output {
            code: -1978335215_i32 as u32,
            stdout: "Found BandiView [Bandisoft.BandiView] Version 8.06\r\nDownloading ...\r\nInstaller hash does not match.\r\n  -\r  / \r\n".into(),
            stderr: String::new(),
        };
        let message = result.failure("설치 실패");
        assert!(message.contains("종료 코드 0x8A150011 (-1978335215)"));
        assert!(message.contains("SHA-256"));
        assert!(message.ends_with("stdout · Installer hash does not match."));
        assert!(!message.contains("Downloading"));
        assert!(!message.contains("stderr"));
    }

    #[test]
    fn maps_common_codes_but_keeps_unknown_ones_and_both_error_messages() {
        for (code, expected) in [
            (0x8a150008, "다운로드"),
            (0x8a150107, "네트워크"),
            (0x80072ee7, "네트워크"),
            (0x800704c7, "UAC"),
            (1602, "취소"),
            (0x8a15010c, "취소"),
            (0x80070005, "권한"),
            (0x8a150019, "관리자"),
            (0x8a15010f, "정책"),
            (0x8a150014, "패키지"),
            (0x8a150017, "패키지"),
            (0x8a150010, "이 PC"),
            (0x8a150045, "원본"),
            (0x8a15010a, "다시 시작"),
            (0xdeadbeef, "0xDEADBEEF"),
        ] {
            let output = Output {
                code,
                stdout: "Earlier\r\nInstaller failed with exit code: 42\n    \r".into(),
                stderr: "이전 줄\n\x1b[31m마지막 오류\x1b[0m\r\n\x1b[?25h".into(),
            };
            let message = output.failure("업데이트 실패");
            assert!(message.contains(expected), "{message}");
            assert!(message.contains("stdout · Installer failed with exit code: 42"));
            assert!(message.contains("stderr · 마지막 오류"));
            assert!(!message.contains(['\x1b', '\r']));
        }
        let output = Output {
            code: 42,
            stdout: "same\n".into(),
            stderr: "same".into(),
        };
        assert_eq!(output.failure("설치 실패").matches("same").count(), 1);
    }

    #[tokio::test]
    async fn drains_split_utf8_overlong_lines_and_unterminated_errors_without_waiting_on_progress()
    {
        let (mut writer, reader) = tokio::io::duplex(7);
        let mut last = String::new();
        let write = async {
            writer.write_all(&vec![b'x'; 12000]).await.unwrap();
            writer
                .write_all("\r\n첫 오류\r\n█▒░ 100%\r\n".as_bytes())
                .await
                .unwrap();
            writer
                .write_all("실패한 항목을 확인하세요".as_bytes())
                .await
                .unwrap();
            writer.shutdown().await.unwrap();
        };
        tokio::join!(write, drain(reader, &mut last));
        assert_eq!(last, "실패한 항목을 확인하세요");
        drain(
            &b"last error\r\n\r   /  \r100%\r   2.01 MB / 3.50 MB\r\n"[..],
            &mut last,
        )
        .await;
        assert_eq!(last, "last error");
        let long = "가".repeat(10000);
        drain(long.as_bytes(), &mut last).await;
        assert!(last.chars().count() <= 401);
        assert!(last.ends_with('…'));
    }
}
