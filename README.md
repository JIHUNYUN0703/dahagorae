<img align="right" src="assets/icon.svg" width="80" height="80" alt="다하고래 고래 아이콘">

# 다하고래 · Dahagorae

**다하고래는 개인 개발자가 무료로 공개하는 Windows 유틸리티입니다.** 설치 없이 EXE 하나로 필요한 앱을 설치하고, 출고 전에 기본 설정과 부품 정보를 확인합니다.

**[Windows x64용 다하고래 v0.3.1 다운로드](https://github.com/JIHUNYUN0703/dahagorae/releases/download/v0.3.1/Dahagorae.exe)** · [릴리스 노트](https://github.com/JIHUNYUN0703/dahagorae/releases/tag/v0.3.1) · [SHA-256](https://github.com/JIHUNYUN0703/dahagorae/releases/download/v0.3.1/Dahagorae.exe.sha256) · [사용 가이드](docs/USAGE.md)

> 앱에 표시되는 버전은 **v0.3.1 HF4**입니다. 내장 앱은 15종이며, 기본 필수 5종과 PC 점검 5종을 일괄 선택할 수 있습니다. 반디뷰는 목록에서 제외했습니다. 기존에 설치한 프로그램과 기본 이미지 앱 설정은 그대로 유지됩니다.
>
> 실제 설치 중 비정상 종료와 재부팅 후 복구 등 [독립 Windows 시험](verification/HF4_MANUAL_CHECKLIST.md)이 남아 있습니다. [이전 버전 v0.3.0](https://github.com/JIHUNYUN0703/dahagorae/releases/tag/v0.3.0)에서는 부품 경고가 출고 카드 요약에서 빠질 수 있으니 부품별 사양도 확인하세요.

Windows 10·11 x64와 [Microsoft Edge WebView2 런타임](https://developer.microsoft.com/microsoft-edge/webview2/)이 필요합니다. WinGet 기능에는 [앱 설치 관리자](https://learn.microsoft.com/windows/package-manager/winget/)가 필요합니다. 인터넷 연결 없이도 로컬 사양 감지와 출고 카드 작성이 가능합니다. 일반 사용자 권한으로 실행하세요.

![다하고래 유틸리티 센터에서 기본 필수 앱 5개를 선택한 화면](docs/screenshots/utility-center.png)

*실제 React 화면에 내장 카탈로그를 넣어 렌더링했습니다. 설치를 시작하기 전 선택 상태입니다.*

## 핵심 기능

| 작업 | 할 수 있는 일 |
| --- | --- |
| 유틸리티 센터 | 필요한 앱만 골라 설치하거나 업데이트합니다. 실행 직전에 버전을 다시 확인하고 한 번에 하나씩 처리합니다. |
| 사양 · 자동 검수 | CPU, GPU, RAM, 물리 디스크, 메인보드와 BIOS를 읽고 기본 설정 7개와 부품 확인 결과를 구분합니다. |
| GPU 드라이버 | 외장 GPU를 우선 안내합니다. 모델과 Windows에 맞는 공식 페이지를 열어 사용자가 직접 다운로드합니다. 드라이버는 설치 대기열에 넣지 않습니다. |
| 안전 마무리 | 파일 확장자, 시작 메뉴 추천, 위젯, 작업표시줄 검색을 비교합니다. 변경 전 백업과 적용 후 재확인, 복원 미리보기를 제공합니다. |
| 출고 카드 | 감지 일시와 버전, 사양, 주의 사항, 종합 결과를 PNG 또는 텍스트로 복사합니다. 사용자 메모는 별도로 표시합니다. |

### 설치할 앱 고르기

| 선택 방법 | 기본 카탈로그 15종 |
| --- | --- |
| 기본 필수 5개 | 반디집, 카카오톡, 네이버 웨일, Discord, Steam |
| PC 점검 5개 | CPU-Z, GPU-Z, HWMonitor Free, CrystalDiskInfo, CrystalDiskMark |
| 개별 선택 | Git, 이음오피스 |
| 전문가 도구 · 처음에는 접힘 | Process Explorer, Autoruns, OBS Studio |

기본·점검 앱 10개만 일괄 업데이트 대상입니다. 검색 결과나 전문가 도구를 펼친 상태에 따라 이 범위가 바뀌지 않습니다. Git, 이음오피스, 전문가 도구와 [사용자 추가 앱](catalog.custom.example.json)은 직접 선택합니다.

Git은 다하고래 실행에 필요하지 않습니다. PC 점검의 [HWMonitor Free](https://www.cpuid.com/softwares/hwmonitor.html)는 무료판입니다. 기존 PC에 설치된 HWiNFO는 그대로 둡니다.

**외부 앱의 사용 조건**은 제작자마다 다릅니다. 업무용으로 사용하거나 고객 PC에 설치할 때에는 앱 정보 또는 작업 확인창에서 [제품별 안내와 공식 약관](docs/THIRD_PARTY.md)을 먼저 확인하세요. 예를 들어 Steam에는 사용 목적에 따른 제한이 있습니다.

### GPU 공식 안내

- **[NVIDIA GeForce](crates/core/src/drivers/nvidia.rs)**　GTX 10·16 / RTX 20·30·40·50의 데스크톱 48종과 노트북 32종을 구분합니다. 공식 모델 목록을 우선 조회하고 실패하면 검증한 내장 ID를 사용합니다. 조건을 확정할 수 없거나 결과 조회가 지연되면 수동 검색을 안내합니다. GTX 10은 보안 업데이트, 나머지는 Game Ready·Studio를 안내합니다.
- **[AMD Radeon](crates/core/src/drivers/radeon.rs)**　RX 5000·6000·7000·9000 계열의 공식 링크 43개를 사용합니다. 데스크톱 모델 38개, 시리즈 4개와 통합 지원 페이지입니다. 모바일·APU는 통합 페이지를 안내합니다. Intel은 제조사 공식 안내로 연결합니다.

## 출고 카드 예시

설치 RAM이 64 GiB로 보고됐지만 두 모듈의 합계는 32 GiB인 **모의 PC**입니다. 실제 [Rust 카드 생성기](crates/core/src/shipping.rs)와 [PNG 렌더러](ui/src/cardImage.ts)를 사용했습니다. [텍스트 출력 보기](verification/shipping-card-sample.txt)

<img src="verification/shipping-card-sample.png" width="620" alt="기본 설정 정상 7개, RAM 용량 불일치 경고 1건, 종합 결과 출고 전 확인 필요">

### 같은 PC의 자동 검수 화면

![기본 설정 검수와 부품 정보 확인이 분리된 자동 검수 화면](docs/screenshots/inspection.png)

*위 카드와 같은 모의 입력으로 렌더링한 다크 테마입니다. 부품 확인 경고를 기본 설정 건수에 더하지 않습니다.*

## 사용 방법

1. **파일 확인**　다운로드한 EXE의 [SHA-256](#무결성-확인)을 확인하고 실행합니다. 소스 코드 ZIP에는 EXE가 없습니다.
2. **앱 설치**　유틸리티 센터에서 **전체 버전 확인**을 누릅니다. 원하는 앱과 배포처를 확인하고 사용 조건에 동의한 뒤 실행합니다.
3. **작업 내역**　앱별 최종 상태와 시도별 로그를 확인합니다. Windows에 등록된 앱을 WinGet에서 찾지 못하면 **설치됨 · 업데이트 확인 필요**로 표시합니다. 중복 설치와 실패 재시도를 건너뛰므로 앱 자체 업데이트를 확인하세요. 재시도 전의 완료 건수와 재부팅 안내는 유지됩니다.
4. **출고 점검**　**사양 · 자동 검수 → 내 PC 감지**를 누릅니다. 확인할 항목을 점검한 뒤 다시 감지합니다. 메모가 있을 때만 유지·비우기·취소를 선택합니다.
5. **공유**　출고 카드에서 감지 일시와 경고를 확인하고 복사합니다. 이름·연락처·PC 이름·식별자가 들어 있지 않은지 직접 확인하세요.

<details>
<summary>실패한 앱만 재시도한 작업 로그 보기</summary>

![5개 완료, 실패 0개, 재시도 1회, 재부팅 필요를 보여 주는 작업 내역](docs/screenshots/work-history.png)

*모의 작업 이력을 실제 화면으로 렌더링한 예시입니다. 실기기 설치 성공 기록은 아닙니다.*

</details>

## 검수 범위와 한계

기본 검수는 메모리 클럭과 **메모리 모듈 구성**, 장치 오류, 모니터 주사율, 최대 연속 미할당 공간, 시스템 드라이브 여유, Secure Boot를 확인합니다. 용량과 설정 속도만으로 실제 메모리 채널 모드나 XMP·EXPO 활성화를 확정하지 않습니다.

- 설치 용량과 모듈 합계가 다르면 두 값을 표시합니다. 일부만 조회했을 때는 불일치를 확정하지 않습니다.
- 경고·미확인·확인 권장 중 하나라도 있으면 **출고 전 확인 필요**로 표시합니다. 조회 실패 자체로 부품 고장을 판정하지 않습니다.
- 온도, 부하, 하드웨어 안정성은 시험하지 않습니다. 디스크 포맷, Windows 설치, BIOS 변경, GPU 드라이버 자동 설치도 수행하지 않습니다.
- 메모와 상세 로그는 현재 실행 중에만 유지합니다. 미완료 설치와 재부팅을 확인할 최소 기록은 사용자별 로컬 앱 데이터에 남습니다. 앱을 다시 열면 해당 작업의 중복 실행을 막습니다. 설치 창이 닫힌 뒤 **설치 상태 다시 확인**을 누르세요. [보류 해제와 기록 관리](docs/USAGE.md#설치-보류와-복구)

## 무결성 확인

두 버전 모두 코드 서명이 없습니다. 다운로드한 폴더에서 다음 PowerShell 명령으로 SHA-256을 구한 뒤 해당 버전의 값과 비교하세요. 다르면 실행하지 마세요.

```powershell
(Get-FileHash -LiteralPath .\Dahagorae.exe -Algorithm SHA256).Hash
```

- [v0.3.1 체크섬](https://github.com/JIHUNYUN0703/dahagorae/releases/download/v0.3.1/Dahagorae.exe.sha256)　`62F19269C3ED54F93A014602E589F32C5DE5C9DECF0777E94E55585DDF117B82`
- [이전 버전 v0.3.0 체크섬](https://github.com/JIHUNYUN0703/dahagorae/releases/download/v0.3.0/Dahagorae.exe.sha256)　`1A8EEB2587D0FDABE6B550CBC4A422BEC3D8531DADD4D324859040CCA4A53584`

### 설치 파일 검증

- 외부 설치 프로그램은 번들에 넣지 않습니다. WinGet 공식 원본과 정확한 패키지 ID를 사용합니다. 설치 결과는 실제 등록 버전을 다시 조회해 판정합니다.
- **반디집**의 WinGet 해시 불일치(`0x8A150011`)에만 [공식 HTTPS 다운로드](crates/win-adapter/src/winget/bandisoft.rs)로 전환합니다. `--ignore-security-hash`를 사용하지 않습니다. 새 파일의 Windows Authenticode 서명, 반디소프트 서명자·조직, 제품명과 버전을 확인한 뒤에만 `/S`로 실행합니다. 검증 실패 시 파일을 정리하고 공식 페이지를 안내합니다.
- **Microsoft 포터블 도구**는 저장 전에 서명·배포자·버전을 확인합니다. 자동 실행하지 않습니다.
- **[이음오피스](https://ieumoffice.com/)**는 [pblsketch의 공식 0.14.2 파일](https://github.com/pblsketch/ieumoffice/releases/tag/v0.14.2)을 직접 선택하고 서명 없는 설치 파일에 별도로 동의해야 받습니다. 크기와 SHA-256을 검사합니다. 각 프로그램의 저작권과 사용 조건은 [원 제작자와 배포처](docs/THIRD_PARTY.md)를 따릅니다.

## 기술 문서

[사용 가이드·판정 기준](docs/USAGE.md) · [변경 내역](docs/releases/v0.3.1.md) · [검증 기록](verification/RESULTS.md) · [독립 환경 시험 절차](verification/E2E_PLAN.md) · [로드맵](docs/ROADMAP.md)

[순수 Rust 코어](crates/core/src/lib.rs)가 판정·대기열·설정 비교를 맡습니다. [Windows 어댑터](crates/win-adapter/src/lib.rs)가 WMI·DXGI·레지스트리와 설치 프로그램에 연결하고, [Tauri v2](src-tauri/src/commands.rs)가 명령과 권한·동시 실행을 관리합니다. [React·TypeScript](ui/src/App.tsx)는 판정 결과를 표시합니다.

## 개발과 빌드

Windows x64에서 Rust 1.92 이상(MSVC), Cargo, rustfmt, Clippy, Visual Studio C++ 도구와 Windows SDK, Node.js와 npm을 준비합니다. 저장소 루트에서 실행하세요.

```powershell
.\build.cmd preflight
.\build.cmd test
.\build.cmd
```

스크립트는 필요한 경우 UI 의존성을 준비하고 프로젝트의 Tauri CLI로 빌드합니다. [경로·디버그 심볼 검사](ui/scripts/check-release.mjs)를 통과하면 루트에 `Dahagorae.exe`를 복사합니다. [개발 실행과 샘플 생성](docs/USAGE.md#빌드와-테스트)

## 라이선스

다하고래 소스는 [MIT License](LICENSE)로 배포합니다. [라이브러리·글꼴·아이콘 고지](assets/notices.json)와 [Rust 표준 라이브러리·빌드 도구 고지](assets/toolchain-notices.json)는 앱 정보에서 오프라인으로도 읽을 수 있습니다. [고래 배경](whale-bg.png)은 생성형 AI로 제작했습니다.
