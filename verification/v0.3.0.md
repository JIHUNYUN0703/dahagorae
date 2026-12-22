# 다하고래 v0.3.0 검증 기록

[프로젝트 소개](../README.md) · [배포 노트](../docs/releases/v0.3.0.md) · [이전 빌드 검증 이력](HISTORY.md)

2026년 12월 18일에 검증한 Windows x64 배포본 기준입니다. 실행 파일은 GitHub Releases의 **v0.3.0 → Assets**에서 배포하는 파일입니다. 소스 저장소에는 [체크섬](../docs/releases/Dahagorae.exe.sha256)만 포함합니다.

## 실행 파일

| 항목 | 확인 결과 |
| --- | --- |
| 형식 | Windows GUI, x64, 제품명·설명·회사명 다하고래, 파일 버전 0.3.0 |
| 크기 | 19,031,552바이트 |
| SHA-256 | `1A8EEB2587D0FDABE6B550CBC4A422BEC3D8531DADD4D324859040CCA4A53584` |
| LegalCopyright · OriginalFilename | `© 다하고래` · `Dahagorae.exe` |
| 코드 서명 | 없음 |

빌드 결과인 `target/release/Dahagorae.exe`와 배포용 `Dahagorae.exe`는 전체 바이트가 일치했습니다. 별도 테스트용 ZIP에 EXE 한 개만 넣고 프로젝트 밖에 압축을 풀어 해시를 다시 확인했습니다. 독립된 WebView2 프로필에서 `다하고래 v0.3` 창이 응답했고 정상 종료 코드는 0이었습니다.

[릴리스 스크립트](../ui/scripts/release.mjs)에서 빌드 경로를 재지정한 뒤 [배포 검사](../ui/scripts/check-release.mjs)를 실행했습니다. 검사 결과는 등록된 패턴과 이 파일에 한정됩니다.

| 검사 범위 | ASCII | UTF-16LE |
| --- | ---: | ---: |
| 사용자 프로필, 개발 환경 및 작업 폴더 경로 | 0건 | 0건 |
| Cargo 레지스트리, Rust 도구 체인 및 컴파일러 경로 | 0건 | 0건 |
| 디버그 파일 참조와 저장소 도메인 | 0건 | 0건 |

COFF 심볼과 CodeView 참조가 없었으며, 내장 HTML·JavaScript·CSS·글꼴·배경을 UI 빌드와 대조했습니다. 재빌드하거나 EXE에 코드 서명을 추가하면 해시가 바뀔 수 있습니다.

## 테스트 결과

| 구분 | 통과 | 확인 범위 |
| --- | ---: | --- |
| Rust 단위·통합 | 127개 | 검수, 설정 비교와 복원, 카탈로그·설치 대기열, Windows 어댑터, GPU 매핑, Tauri 명령 |
| UI 및 배포 스크립트 | 52개 | 사용자 흐름, 출고 카드 렌더링, 배포 파일 검사 |
| 별도 실환경 검사 | 7개 | NVIDIA 4개, 반디소프트 2개, Microsoft 포터블 도구 1개 |

기본 실행에서 제외한 Rust 외부 연동 검사 11개 중 위의 7개를 별도로 실행했습니다. 7개는 127개와 중복되지 않습니다. rustfmt, Clippy(전체 대상 경고 금지), Prettier, TypeScript·Vite 및 Tauri v2 릴리스 빌드도 통과했습니다.

### GPU와 포터블 도구

- NVIDIA는 실기기 조회와 모의 GPU 조건을 이용해 실제 공식 서비스 응답을 대조했습니다. GTX 10 보안 업데이트, GTX 16과 RTX 20·30·40·50의 Game Ready·Studio 분기를 확인했습니다. [제품 ID 매핑](../crates/core/src/drivers/nvidia.rs)에는 데스크톱 48종과 노트북 32종이 있습니다. 모든 GPU를 물리적으로 장착해 검사하지는 않았습니다.
- [AMD 검사](../crates/core/tests/drivers.rs)는 모의 모델명으로 한국어 모델별·시리즈별 URL과 모바일·APU의 통합 지원 분기를 확인했습니다. AMD 페이지 실조회는 위 실환경 7개에 포함되지 않습니다.
- Microsoft Sysinternals의 Process Explorer와 Autoruns를 임시 폴더에 받아 배포자 서명과 버전을 확인했습니다. 두 프로그램은 실행하지 않았습니다.

## 반디뷰와 반디집

WinGet v1.30.320의 `show --id <패키지 ID> --exact --source winget --architecture x64`에서 공식 주소와 SHA-256을 확인했습니다. 설치 스위치는 WinGet 매니페스트와 [반디뷰 설명서](https://kr.bandisoft.com/bandiview/help/setup_parameter/), [반디집 설명서](https://kr.bandisoft.com/bandizip/help/setup_parameter/)로 대조했습니다. 두 제품 모두 `/S`를 사용합니다.

| x64 제품 | WinGet 임시 다운로드 | 공식 파일을 별도로 받아 확인한 결과 |
| --- | --- | --- |
| [반디뷰 8.06](https://github.com/microsoft/winget-pkgs/blob/master/manifests/b/Bandisoft/BandiView/8.06/Bandisoft.BandiView.installer.yaml) | `0x8A150011` · `Installer hash does not match.` · 전환 대상 | `https://bandisoft.app/bandiview/BANDIVIEW-SETUP-X64.EXE` · 19,129,968바이트 · 서명 유효 |
| [반디집 8.02](https://github.com/microsoft/winget-pkgs/blob/master/manifests/b/Bandisoft/Bandizip/8.02/Bandisoft.Bandizip.installer.yaml) | `0` · 해시 일치 · WinGet 경로 유지 | `https://bandisoft.app/bandizip/BANDIZIP-SETUP-STD-X64.EXE` · 12,582,352바이트 · 서명 유효 |

실제 WinGet 다운로드에서 반디뷰는 해시가 일치하지 않아 전환 대상이 됐고 반디집은 검증을 통과했습니다. [공식 파일과 WinGet 해시 비교](HISTORY.md#반디뷰와-반디집)는 검사 시점의 값입니다. 두 제품 모두 고정 URL에서 배포하므로 이후 파일이 바뀔 수 있습니다.

- **실제 다운로드와 검증** · [앱의 다운로드·서명 검증 경로](../crates/win-adapter/src/winget/bandisoft.rs)로 고정 HTTPS 주소 두 곳에서 리디렉션 없이 새 파일을 받았습니다. Windows 다운로드 정책 적용 후 파일을 다시 해시하고 [WinVerifyTrust](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust) 결과 0과 서명 인증서의 CN·O가 모두 `Bandisoft International Inc.`인지 확인했습니다. 별도로 실행한 `Get-AuthenticodeSignature`도 두 파일 모두 `Valid`였습니다.
- **실행 직전까지 확인** · 두 제품의 파일 설명·버전을 대조하고, 실제 Windows 실행 구조체의 동작 `open`, 임시 파일 경로, 인수 `/S`, 실행 기준 폴더를 검사했습니다. 서명이 유효해도 다른 제품의 파일을 넣은 경우와 불완전한 파일은 차단했습니다. 검증 중 쓰기 접근이 거부됐으며 종료 후 임시 파일과 폴더가 삭제됐습니다.
- **모의 테스트** · 내장 두 제품의 설치·업데이트 해시 오류만 전환하며 다른 앱, 사용자 목록, 네트워크 오류 및 권한 거부를 제외합니다. 잘못된 서명자, Windows 신뢰 검사 실패, 구버전, 취소, 등록 정보 변경, 종료 코드 0·3010·1603·1641 및 UAC 거부를 검사했습니다. 종료 후 목표 버전이 확인돼야 완료로 표시합니다. 작업 내역의 전환 사유와 오류 원문, 다운로드·검증 실패 시 공식 페이지 안내, 다음 앱 진행도 확인했습니다.
- **미실행** · 설치 프로그램을 실행하지 않았습니다. 실제 UAC 승인과 설치·업데이트 후 동작은 검증하지 않았습니다. Windows 설정이나 클립보드는 변경하지 않았습니다.

## 재현 방법

Windows x64에서 Rust와 Cargo 1.100.1, MSVC 14.51, Node.js 26.15.0과 npm 11.21.3으로 검사했습니다. [빌드 가이드](../docs/USAGE.md#빌드와-테스트)의 준비를 마친 뒤 저장소 루트에서 실행합니다.

```powershell
.\build.cmd preflight
.\build.cmd test
npm.cmd --prefix ui run release
```

아래는 네트워크 연결과 WinGet이 필요한 실환경 검사입니다. GPU 조회 일부는 지원되는 NVIDIA GPU와 Windows 환경이 필요합니다. 프로그램을 설치하거나 드라이버를 내려받지 않습니다.

```powershell
cargo test --locked -p win-adapter --lib -- --ignored --nocapture --test-threads=1 live_bandisoft_download_only live_bandisoft_signed_dry_run
cargo test --locked -p win-adapter --lib -- --ignored --nocapture --test-threads=1 live_portable_staging live_nvidia_
```
