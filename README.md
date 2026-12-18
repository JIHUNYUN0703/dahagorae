<img align="right" src="assets/icon.svg" width="82" height="82" alt="다하고래 고래 아이콘">

# 다하고래 · Dahagorae

**Windows PC 초기 세팅과 출고 전 점검을 위한 무설치 단일 EXE**

Rust + Tauri v2 · React + TypeScript · Windows 10/11 x64

Windows를 새로 설치한 PC에서 필요한 앱을 일괄 설치·업데이트하고 하드웨어를 점검합니다. GPU에 맞는 공식 드라이버 페이지를 열거나, 부품 정보와 검수 결과를 한 장의 출고 카드로 공유할 수 있습니다.

[시작하기](#시작하기) · [사용 가이드](docs/USAGE.md) · [v0.3.0 배포 노트](docs/releases/v0.3.0.md) · [검증 기록](verification/RESULTS.md) · [MIT 라이선스](LICENSE)

![다하고래 유틸리티 센터에서 기본 필수 앱 6개를 선택한 모습](docs/screenshots/utility-center.png)

*유틸리티 센터 · v0.3 검증용 화면. 실제 PC에 앱을 설치하지 않고 선택 상태를 재현했습니다.*

## 시작하기

1. 이 저장소의 **Releases → v0.3.0 → Assets**에서 `Dahagorae.exe`를 받습니다. 소스 코드 ZIP에는 실행 파일이 들어 있지 않습니다.
2. 파일을 받은 폴더에서 PowerShell로 SHA-256을 계산하고 [공개된 해시](docs/releases/Dahagorae.exe.sha256)와 비교합니다. 값이 다르면 실행하지 마세요.
3. 일반 권한으로 실행합니다. **전체 버전 확인**으로 상태를 조회하거나 **사양 · 자동 검수 → 내 PC 감지**로 점검을 시작합니다.

```powershell
(Get-FileHash -LiteralPath .\Dahagorae.exe -Algorithm SHA256).Hash
```

**실행 환경**은 Windows 10·11 x64와 [Microsoft Edge WebView2 런타임](https://developer.microsoft.com/microsoft-edge/webview2/)입니다. WinGet 기능에는 [앱 설치 관리자](https://learn.microsoft.com/windows/package-manager/winget/)가 필요합니다. v0.3.0 실행 파일은 코드 서명되지 않았습니다. Windows에서 보안 경고나 관리자 승인을 요청할 수 있습니다.

## 유틸리티 센터

기본 목록은 16종입니다. 처음에는 모두 미선택이며 **전체 선택**은 현재 화면에 보이는 두 프리셋의 앱만 선택합니다.

| 선택 방식 | 포함된 앱 |
| --- | --- |
| 기본 필수 · 6종 | 반디집, 카카오톡, 반디뷰, 네이버 웨일, Discord, Steam |
| PC 점검 · 5종 | CPU-Z, GPU-Z, HWiNFO, CrystalDiskInfo, CrystalDiskMark |
| 개별 선택 · 2종 | Git, 이음오피스 |
| 전문가 도구 · 3종 | Process Explorer, Autoruns, OBS Studio. 처음에는 접혀 있습니다. |

실행 직전에 설치 상태를 다시 읽고 한 번에 하나씩 처리합니다. **업데이트만 선택**으로 범위를 좁히거나 [예시 파일](catalog.custom.example.json)을 실행 파일 옆의 `catalog.custom.json`으로 복사해 WinGet 패키지를 추가할 수 있습니다.

### 작업 내역

일반적인 설치 실패는 기록하고 다음 앱으로 넘어갑니다. **작업 내역 → 작업 로그**에서 WinGet 종료 코드, 표준 출력·표준 오류의 마지막 유효 줄과 한국어 안내를 확인하고 실패한 앱만 다시 시도할 수 있습니다. 진행 중인 설치의 종료 여부가 불확실하면 남은 대기열을 멈춥니다.

<!--
![작업 내역에서 앱별 종료 코드와 원문을 확인하고 실패 항목만 재시도하는 화면](docs/screenshots/work-history.png)
-->

실제로 반디뷰 8.06을 WinGet으로 내려받았을 때의 진단 예시입니다.

```text
WinGet 설치 실패 · 종료 코드 0x8A150011 (-1978335215)
설치 파일의 SHA-256이 WinGet 목록과 달라 실행을 차단했습니다.
stdout · Installer hash does not match.
```

## 사양 감지와 출고

- **사양 · 자동 검수**에서 CPU, GPU, 메모리, 저장장치, 메인보드, BIOS와 모니터 정보를 읽습니다. 메모리 속도·채널 구성, 장치 오류, 주사율, 미할당 디스크, 시스템 드라이브 여유 공간, Secure Boot 등 7개 항목을 점검합니다. [판정 기준](docs/USAGE.md#사양과-자동-검수)
- **안전 마무리**에서 파일 확장자, 시작 메뉴 추천, 위젯, 작업표시줄 검색 설정의 변경 전후를 비교합니다. 사용자 확인과 백업 검증을 거쳐 적용하고, 복원할 때도 변경 내용을 미리 보여 줍니다. 디스크 포맷과 Windows 설치는 수행하지 않습니다.
- **출고 카드**에서 검수 요약과 선택 메모를 PNG 또는 텍스트로 복사합니다. PC 이름, 시리얼 번호, MAC 주소는 카드에 넣지 않습니다. [PNG 예시](verification/shipping-card-sample.png) · [텍스트 예시](verification/shipping-card-sample.txt)

## GPU 공식 드라이버 안내

내장·외장 GPU가 함께 있으면 외장 GPU를 우선 안내합니다. 드라이버는 설치 대기열에 넣지 않습니다. 모델과 운영체제를 확인한 뒤 제조사 페이지에서 직접 다운로드하세요.

**[NVIDIA GeForce](crates/core/src/drivers/nvidia.rs)** · GTX 10·16 / RTX 20·30·40·50 총 **80종**(데스크톱 48종, 노트북 32종)을 구분합니다. GTX 10은 **보안 업데이트**를, 나머지 지원 시리즈는 **Game Ready**와 **Studio**를 조회합니다.

[드라이버 조회](crates/win-adapter/src/nvidia.rs)는 다음 세 단계로 진행합니다.

1. NVIDIA 공식 제품 목록에서 시리즈와 모델 ID를 찾습니다. 목록은 실행 중에만 캐시합니다.
2. 동적 매핑에 실패하면 검증된 내장 ID로 조회합니다. 모델 접미사와 노트북 여부, Windows 10·11 x64를 구분합니다.
3. 조건이나 공식 결과를 확인할 수 없거나 5초 안에 조회를 마치지 못하면 [NVIDIA 수동 검색](https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm)을 안내합니다.

**[AMD Radeon](crates/core/src/drivers/radeon.rs)** · RX 5000·6000·7000·9000 시리즈를 한국어 공식 페이지에 연결합니다. 공식 링크 43개는 데스크톱 모델 38개, 시리즈 4개, [통합 지원](https://www.amd.com/ko/support/download/drivers.html) 1개로 구성됩니다. 정확한 모델이 없으면 확인된 시리즈로, 모바일·APU·기타 라데온은 통합 지원으로 안내합니다.

## 보안과 무결성

외부 앱 설치 파일은 다하고래에 포함하지 않습니다. 기본 경로에서는 Microsoft WinGet의 공식 원본과 정확한 패키지 ID를 확인합니다. 설치 프로그램이 종료된 뒤에도 등록된 버전을 확인해야 완료로 표시합니다.

| 상황 | 처리 방식 |
| --- | --- |
| WinGet 해시 불일치 | `--ignore-security-hash`로 우회하지 않습니다. **반디뷰·반디집** 설치·업데이트가 `0x8A150011`로 끝난 경우에만 별도 검증 경로로 전환하고 작업 내역에 사유를 표시합니다. |
| [반디소프트 공식 파일](crates/win-adapter/src/winget/bandisoft.rs) | 거부된 파일을 재사용하지 않고 `bandisoft.app`의 고정 HTTPS 주소에서 다시 받습니다. 리디렉션을 차단하고 [Windows Authenticode](crates/win-adapter/src/signature.rs), 서명자 이름·조직 `Bandisoft International Inc.`, 제품명과 버전을 확인합니다. 모두 통과해야 [반디뷰](https://kr.bandisoft.com/bandiview/help/setup_parameter/)·[반디집](https://kr.bandisoft.com/bandizip/help/setup_parameter/)을 `/S`로 무인 설치합니다. 검증 실패 시 즉시 임시 파일을 삭제하고 공식 페이지를 안내합니다. |
| [Microsoft 포터블 도구](crates/win-adapter/src/portable.rs) | Process Explorer와 Autoruns는 버전 조회 시에도 공식 파일을 임시로 받습니다. 실행에 사용할 파일을 저장하기 전 Authenticode 서명, Microsoft 배포자와 버전을 검증합니다. 자동 실행하지 않습니다. |
| [배포용 EXE 검사](ui/scripts/check-release.mjs) | 빌드 경로를 재지정하고 디버그 심볼을 제거합니다. v0.3.0 파일 전체에서 지정한 로컬 경로·개인정보 관련 문자열은 ASCII와 UTF-16LE 모두 **0건**입니다. |

### 서드파티 소프트웨어와 외부 링크

화면에 표시되는 앱의 저작권과 상표권은 각 제작자와 권리자에게 있습니다. 설치·사용에는 각 제품의 약관이 적용됩니다. [앱별 제작자와 공식 배포처](docs/THIRD_PARTY.md)를 확인하세요.

**이음오피스**는 별도 선택 항목입니다. 공식 사이트는 사용자가 링크를 누를 때 열립니다. 앱을 직접 선택하고 **설치 파일에 코드 서명이 없다는 안내에 별도로 동의**해야 외부 배포처에서 파일을 받습니다. [지정한 0.14.2 파일](crates/win-adapter/src/office.rs)의 크기와 SHA-256을 확인한 뒤 설치 창에서 진행합니다.

- 원 제작자 / 공식 배포 URL · [pblsketch / 이음오피스](https://ieumoffice.com/) · [공식 v0.14.2 릴리스](https://github.com/pblsketch/ieumoffice/releases/tag/v0.14.2)
<!-- 추가 출처 형식 [원 제작자 / 공식 배포 URL] -->

## 설계와 검증

| 구성 | 역할 |
| --- | --- |
| [crates/core](crates/core/src/lib.rs) | 운영체제에 의존하지 않는 Rust 도메인 로직. 검수 판정, GPU 매핑, 대기열, 설정 비교·복원 |
| [crates/win-adapter](crates/win-adapter/src/lib.rs) | Windows API, WMI·DXGI, 레지스트리, WinGet, 서명 검사와 Tokio 비동기 작업 |
| [src-tauri](src-tauri/src/commands.rs) | Tauri v2 명령, 진행 이벤트, 동시 작업 제어와 관리자 작업 분리 |
| [ui](ui/src/App.tsx) | React · TypeScript · Vite 기반 네 탭과 라이트·다크 테마 |

**v0.3.0 검증** · Rust 단위·통합 테스트 **127개**, UI 테스트 **52개**, 별도 실환경 검사 **7개** 통과. 실환경 검사에서는 공식 파일을 받아 서명과 실행 인수까지 확인했습니다. 설치·업데이트 결과와 관리자 승인 거부는 모의 테스트로 확인했습니다. [검증 범위와 재현 명령](verification/RESULTS.md)

### 빌드와 테스트

Windows x64에서 Rust 1.92 이상(MSVC), rustfmt, Clippy, Visual Studio C++ 빌드 도구와 Windows SDK, Node.js와 npm을 준비합니다. 저장소 루트에서 실행하세요.

```powershell
.\build.cmd preflight
.\build.cmd test
.\build.cmd
```

필요한 경우 스크립트가 `ui` 의존성을 설치합니다. 마지막 명령은 프런트엔드와 Tauri 릴리스를 빌드하고 경로 검사를 통과한 EXE를 프로젝트 루트에 복사합니다. [개발 실행과 개별 테스트](docs/USAGE.md#빌드와-테스트)

## 라이선스

다하고래 소스 코드는 [MIT License](LICENSE)로 배포합니다. 포함된 라이브러리·글꼴·아이콘의 라이선스는 [서드파티 고지](assets/notices.json)와 앱 정보에서 확인할 수 있습니다.

앱에 사용한 [고래 배경 이미지](whale-bg.png)는 생성형 AI로 제작했습니다.
