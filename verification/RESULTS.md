# 다하고래 v0.3.1 로컬 검증 결과

[프로젝트 소개](../README.md) · [사용 가이드](../docs/USAGE.md) · [공개 v0.3.0 기록](v0.3.0.md) · [독립 환경 시험](E2E_PLAN.md)

정식 릴리스 [v0.3.1](https://github.com/JIHUNYUN0703/dahagorae/releases/tag/v0.3.1)의 표시 버전은 **v0.3.1 HF4**입니다. 아래 첫 번째 절이 배포 파일에 해당합니다. 이전 빌드의 판정과 해시는 검증 당시 기록이며 개발 PC의 세부 정보는 생략했습니다.

## Hotfix 4 · 기본 이미지 앱 유지 · 2026년 12월 28일

[HF4-RC-01 수정본](HF4_RC01_FIX.md)에서 반디뷰를 내장 카탈로그와 기본 필수 프리셋에서 제외했습니다. 전용 링크, 약관, 등록명 매칭과 서명 검증 설치 경로도 정리했습니다. 반디집의 해시 불일치 대응, 사용자 추가 목록과 기존 설치 보류 기록은 유지합니다. 프로그램을 삭제하거나 이미지 파일 연결을 바꾸는 작업은 없습니다.

| 로컬 검사 | 변경 전 | 변경 후 |
| --- | ---: | ---: |
| Rust | 216 PASS | 218 PASS |
| UI·배포 | 102 PASS | 103 PASS |
| 합계 | 318 PASS | 321 PASS |

- 기존 코드에서 새 검사 3개가 실패하는 것을 확인했습니다. 변경 후 내장 대기열은 반디뷰 단독·혼합 요청을 설치와 업데이트 모두에서 거부합니다. 전용 약관과 다운로드 바로가기가 사라졌으며, 이전 버전 정보가 남은 모의 상황에서도 일괄 업데이트 요청은 두 프리셋의 10개 ID만 포함했습니다.
- 내장 앱 15종과 약관 15종의 ID와 순서를 대조했습니다. 기본 필수 5종, PC 점검 5종, 개별 선택 5종입니다. 6개 작업의 오류·재시도·재부팅 검사는 기본 필수에 CPU-Z를 직접 추가해 유지했습니다.
- `.\build.cmd test`, 고지 검사와 모의 화면 생성이 통과했습니다. [유틸리티 센터](../docs/screenshots/utility-center.png)와 [작업 내역](../docs/screenshots/work-history.png)은 모의 입력으로 렌더링했습니다. 8개 화면을 580×480과 960×640에서 확인했습니다.
- 이번 빌드의 외부 연동 11개는 **NOT TESTED**입니다. [독립 Windows 시험](E2E_PLAN.md)은 19개 BLOCKED, 9개 NOT TESTED입니다. 실제 설치·업데이트·삭제, 기본 앱 변경 및 재부팅을 수행하지 않았습니다.

별도 Windows x64 빌드가 통과했습니다. 파일·제품 버전은 `0.3.1`, 표시 버전은 `v0.3.1 HF4`입니다. EXE에서 압축 자산 7개를 확인하고 HTML 제목·참조와 나머지 6개 자산을 빌드 결과와 대조했습니다. 기존 후보에서 검출된 반디뷰 이름, WinGet ID, 공식 URL과 설치 파일명이 이 빌드에서는 검출되지 않았습니다.

- 검증본은 19,424,256바이트로 직전 수정본보다 512바이트 작습니다. SHA-256은 `62F19269C3ED54F93A014602E589F32C5DE5C9DECF0777E94E55585DDF117B82`입니다.

### 실제 창 확인 및 루트 EXE 교체

- **검증본 직접 실행 PASS**　Windows 접근성 API로 `다하고래 v0.3.1 HF4` 창에서 전문가 도구까지 펼쳐 15개 앱을 확인했습니다. `반디뷰`와 `BandiView` 검색 결과는 각각 0개였습니다. 앱 정보의 공식 약관 15개에도 반디뷰는 없고 반디집은 남아 있었습니다.
- **루트 교체 및 재실행 PASS**　기존 루트 EXE(19,402,240바이트, SHA-256 `B6BB250FC5A52F80112863958E354C72DDCE88717A03497CEFC0389B49EB1CC0`)를 별도 백업하고 검증본으로 교체했습니다. 루트에서 다시 실행해 기본 필수 선택 후 선택한 앱만 표시했을 때 반디집, 카카오톡, 네이버 웨일, Discord, Steam 5개가 보였습니다. 선택을 해제하고 창을 닫았습니다.
- 두 실행 모두 정상 종료했고 루트 EXE와 검증본, 별도 빌드의 릴리스 EXE는 전체 바이트가 일치했습니다. 직접 실행 결과는 자동 검사 321개에 더하지 않았습니다.

## Hotfix 4 · 2026년 12월 22일

**로컬 회귀 286개 PASS, 실패 0개. Windows x64 빌드와 최종 EXE 단독 실행 PASS.** 외부 연동과 독립 Windows 환경의 설치·재부팅 시험은 진행하지 않았습니다. 공개 배포 전 확인이 남아 있습니다.

### 기준선과 복구용 사본

GitHub 비교 기준은 `release/v0.3.1`의 `45c9a8ea4b06a0ad9037d874294a6403f34cc378`입니다. 실제 수정 기준은 로컬 `main`의 `c52c6d28cd14dc4e1e99ea158f54c8668260e3a6` 위 HF3 작업 트리입니다. 기존 변경 58개와 미추적 26개를 포함해 소스·문서 148개와 루트 EXE를 별도 보관했습니다. 파일별 SHA-256 목록 152건에는 릴리스 EXE와 기존 설정 백업 2개의 해시도 포함합니다. 기존 사용자 백업은 변경하지 않았습니다.

수정 전 `.\build.cmd test`에서 Rust 169개, UI·배포 91개, 총 260개가 통과했습니다. HF3 원본은 19,228,160바이트이며 SHA-256은 `B64133A77F07802F3E909CAB2BEB4C111543FD3C4C066CEC19BE0E8EFBF62E3A`입니다.

### 두 결함의 수정 전후 재현

아래 설치 호출은 모의 포트 호출입니다. 저장·잠금·교체는 격리된 임시 디렉터리의 실제 파일을 사용했습니다.

| 입력 또는 관찰값 | HF3에서 재현 | HF4에서 확인 |
| --- | --- | --- |
| 카카오톡 등록 확인, WinGet 설치 목록에서 정확한 ID를 찾지 못함 | `Unknown → Fail → Failed` | `Unlinked → UpdateCheck`, 설치됨 · 업데이트 확인 필요 |
| 기본 6종 처리 / 신규 완료 / 실패 / 업데이트 확인 필요 | 6 / 5 / 1 / 0 | 6 / 5 / 0 / 1 |
| 카카오톡 설치 호출 / 일반 재시도 대상 수 | 0 / 1 | 0 / 0 |
| 시간 초과 후 같은 세션에서 다시 요청 | 차단 | 차단 |
| 같은 폴더를 새 인스턴스에서 열고 같은 앱 요청 | 기록 파일 0개, 추가 호출 1회 | 기록·잠금 파일 2개, 추가 호출 0회 |

- **설치 판정**　WinGet의 패키지 정보 조회가 성공하고 설치 목록에서 정확한 ID를 찾지 못했을 때 Windows 등록과 대조해 미연결 여부를 판단합니다. 한글·영문 등록명, 버전 유무, 유사 이름, 업데이트 제공, 미설치와 조회 오류를 구분합니다. 표시 이름만 일치하는 사용자 추가 앱은 설치를 확정하지 않습니다. 버전이 누락되면 최신이라고 표시하지 않습니다.
- **집계와 재시도**　카카오톡과 별도로 Steam이 한 번 실패하는 모의 작업에서 완료 4개·실패 1개·업데이트 확인 필요 1개를 확인했습니다. Steam만 재시도한 뒤 완료 5개·실패 0개·업데이트 확인 필요 1개였고, 이전 오류와 재부팅 안내를 유지했습니다.
- **보류와 복구**　실행 전에 사용자별 `%LOCALAPPDATA%\Dahagorae\install-state`에 배타 잠금을 잡고 스키마 1의 `pending.json`을 같은 폴더의 임시 파일에 쓴 뒤 동기화하고 원자적으로 교체합니다. 초기 저장에 실패하면 설치를 시작하지 않습니다. 앱 ID, 작업 종류·식별자·시각, 이전·목표 버전, 단계, 프로세스 ID·생성 시각, 부팅 정보와 재부팅 플래그를 사용합니다. 계정명, PC 이름, 경로, 설치 명령, 전체 로그는 저장하지 않습니다.
- **재실행**　프로세스 종료와 목표 버전 도달을 함께 확인합니다. 재부팅 요구가 있으면 Windows 재시작도 확인합니다. 기록이 오래됐거나 앱이 미설치로 조회되거나 다하고래를 다시 열었다는 이유만으로 보류를 해제하지 않습니다. 손상·누락·구형 기록은 새 설치를 차단합니다. 재확인 후 명시적으로 해제할 때도 실행 중인 설치와 변경된 작업 식별자를 재검사합니다. 복구 동작은 설치를 호출하지 않습니다. [확인 및 해제 방법](../docs/USAGE.md#설치-보류와-복구)

### 테스트 우선 검증과 재검토

1. 구현 전 등록 판정·6종 혼합·재개 3개 Rust 시험이 실패했습니다. UI도 미연결 상태 2개와 보류 처리 5개에서 기존 동작으로 실패했습니다. 같은 입력을 수정 후 다시 통과시켰습니다.
2. 별도 Rust 테스트 프로세스가 완료 처리 없이 종료한 뒤 부모 프로세스에서 파일을 다시 읽어 중복 실행 차단을 확인했습니다. 실제 설치 프로그램을 비정상 종료하지 않았습니다. 저장 실패, 파일 교체 거부, 훼손·잘림·버전 불일치, 오래된 기록, 늦은 종료, 재부팅, 다중 앱, 변경된 카탈로그, 취소·거부·실패와 정상 완료도 검사했습니다.
3. 별도로 구성한 2차 검토 입력에서 CPU-Z 버전 뒤의 아키텍처 표기, 종료 통지를 놓친 작업의 재판정, 오래된 해제 요청을 재현해 수정했습니다. 보류 앱의 재시도 버튼, 복구 화면의 버전 표시, 종료 시 기록 교체 실패 전달도 수정하고 다시 검사했습니다. 동일 작업자가 새 입력으로 재검토했으며 외부 검증자의 인증은 받지 않았습니다.
4. 기존 시험에서 Windows 등록 후 패키지 미연결, 조회 오류, 미확정 설치의 재조회에 관한 기대값을 세분화했습니다. 실제 실패·재시도·버전 검증과 중복 설치 차단은 계속 단언합니다. 표시 버전 기대값과 모의 카드·화면을 HF4로 동기화했습니다.

### 최종 검사와 실행 파일

| 검사 | 결과 | 근거와 범위 |
| --- | --- | --- |
| `.\build.cmd preflight` | PASS | Rust·Cargo 1.100.1, MSVC x64, Node 26.15.0, npm 11.21.3 |
| `cargo test --workspace --all-targets --locked` | 187 PASS · 0 FAIL | 외부 연동 11개 NOT TESTED |
| `npm --prefix ui test` | 99 PASS · 0 FAIL | 4개 테스트 파일, UI 및 배포 관련 검사 |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS | 포맷 및 경고 검사 |
| `npm --prefix ui run format:check`, `npm --prefix ui run build` | PASS | Prettier, TypeScript, Vite 및 PNG 최적화 |
| `npm --prefix ui run notices -- --check` | PASS | 일반 고지 258개 구성요소·162개 본문, 도구 고지 18개 구성요소·224개 본문 |
| `npm --prefix ui run samples` | PASS | Rust·React·Canvas 모의 카드 및 화면. 라이트·다크 내보내기 일치 |
| `.\build.cmd test` | PASS | 위 Rust·UI 시험과 포맷·Clippy·UI 빌드를 포함. 추가 합산하지 않음 |
| `npm --prefix ui run release`, `.\build.cmd` | PASS | 후보 검사 뒤 표준 빌드로 루트 교체. 최종본을 별도로 재검사 |
| [독립 환경 계획](E2E_PLAN.md) | 19 BLOCKED · 9 NOT TESTED | 기존 20건 유지, 21~28번 추가. 외부 연동 11개와 별도 관리 |

**최종 합계는 Rust 187개와 UI·배포 99개, 총 286개 PASS입니다.** HF3보다 Rust 18개, UI 8개 늘었습니다. 기준선과 부분 재실행, GPU 128조합의 각 입력, 별도 수동 검사는 중복 합산하지 않았습니다.

| 항목 | HF4 실측 |
| --- | --- |
| SHA-256 | `B6BB250FC5A52F80112863958E354C72DDCE88717A03497CEFC0389B49EB1CC0` |
| 형식과 크기 | Windows x64 PE32+, 19,402,240바이트. HF3 대비 174,080바이트 증가 |
| 빌드 대조 | `Dahagorae.exe`와 `target/release/Dahagorae.exe` 전체 바이트 일치. 파일·제품 버전 `0.3.1` |
| 내장 프런트엔드 | EXE 내부의 Brotli 데이터를 해제해 배포용 자산 6개와 바이트 대조. HTML 제목과 JS·CSS 참조 확인. 총 7개 확인 |
| 경로 검사 | [배포 검사](../ui/scripts/check-release.mjs) 16개 패턴을 ASCII와 UTF-16LE로 검색해 0건. CodeView RSDS 없음 |
| 단독 실행 | 동일 해시 EXE만 있는 폴더에서 실행. 창·사이드바·앱 정보 `v0.3.1 HF4`, 16종, 기본 6개·점검 5개·일괄 11개, HWMonitor Free, Rust 고지 제목 1회와 이어지는 목차 확인. 창 닫기 후 종료 코드 0 |

검사 과정에서 보조 스크립트가 `HWMonitor Free`를 JS에서만 찾아 처음에 실패했습니다. 이름은 Rust 카탈로그가 제공하므로 JS의 앱 ID와 EXE의 무료판 이름·PRO 안내를 각각 대조했습니다. 기존 배포 검사 조건은 그대로 유지했습니다. 루트 교체 전 후보와 최종본은 두 곳의 빌드 시각 값에서 4바이트 달랐습니다. 위 해시는 최종본 기준입니다.

### HF4 변경 파일

기준은 작업 직전 HF3 사본입니다. 기존 파일 38개를 수정하고 6개를 추가했습니다. 루트·릴리스 EXE와 로컬 검증 임시 파일은 이 수에서 제외합니다. 의존성, 패키지 버전, 카탈로그 및 [공개 v0.3.0 체크섬](../docs/releases/Dahagorae.exe.sha256)은 유지했습니다.

| 범위 | 파일 | 변경 이유 |
| --- | --- | --- |
| `crates/core` | `src/utility.rs`, `tests/utility.rs`, `tests/assessment.rs` | 상태·판정·집계, 재시도와 출고 카드 기대값 |
| `crates/win-adapter/src` | `lib.rs`, `installer.rs`, `utilities.rs`, `office.rs`, `portable.rs`, `winget.rs`, `winget/bandisoft.rs`, `winget/diagnostics.rs` | 등록명과 버전 판정, 설치 경로별 기록, 늦은 종료·재부팅 신호 |
| `crates/win-adapter/src` 신규 | `recovery.rs`, `recovery/storage.rs`, `recovery/windows.rs`, `recovery_tests.rs`, `winget/registration_tests.rs` | 기록·복구, Windows 재조회, 저장 및 등록 회귀 시험 |
| `src-tauri/src` | `commands.rs`, `main.rs` | 시작·재조회·실행 직전 검사와 명시적 해제 명령 |
| `ui/src` | `InstallationRecovery.tsx`(신규), `UtilityCenter.tsx`, `UtilityQueue.tsx`, `UtilityVersion.tsx`, `bridge.ts`, `controller.ts`, `model.ts`, `queueSession.ts`, `styles.css`, `utility.css` | 보류 안내 및 확인, 상태 필터·집계·재시도와 IPC |
| 표시와 테스트 | `assets/display-version.txt`, `ui/scripts/samples.mjs`, `ui/tests/cardImage.test.ts`, `ui/tests/sampleView.tsx`, `ui/tests/workflows.test.tsx` | 표시 버전과 재현용 화면·동작 검증 |
| 모의 출력 | `docs/screenshots/inspection.png`, `docs/screenshots/utility-center.png`, `docs/screenshots/work-history.png`, `verification/shipping-card-sample.json`, `verification/shipping-card-sample.png`, `verification/shipping-card-sample.txt` | 동일한 HF4 표시 및 카드 출력 동기화 |
| 문서 | `README.md`, `docs/USAGE.md`, `docs/releases/v0.3.1.md`, `verification/E2E_PLAN.md`, `verification/RESULTS.md` | 이용 방법, 검증 결과와 독립 시험 계획 |

### 검증 한계와 배포 판단

보호 범위는 동일 Windows 사용자입니다. 기록과 잠금 파일이 모두 없어지면 최초 실행과 구별할 수 없습니다. 체크섬은 손상을 탐지하며 파일 작성 주체를 인증하지 않습니다. 설치 프로그램이 별도 자식 프로세스에 작업을 넘기거나, 프로세스 정보·종료 코드·부팅 정보가 유실되는 상황은 현재 증거만으로 확정할 수 없습니다. 불명확하면 사용자가 설치 창과 등록 상태를 직접 확인해야 합니다.

이번 로컬 검증은 통과했습니다. 실제 WinGet 연결 실패, 설치 중 비정상 종료·시간 초과, 늦은 종료, 재부팅 전후 등록 상태는 승인된 별도 Windows 환경에서 검증할 때까지 정식 배포를 보류하는 편이 안전합니다. 개발 PC에서는 외부 앱 설치·변경, 설정 적용, 재부팅, 클립보드 쓰기와 메시지 전송을 실행하지 않았습니다. Git 게시 및 Release 변경도 수행하지 않았습니다.

## Hotfix 3 · 2026년 12월 21일

**Rust 표준 라이브러리 고지 제목 중복 수정 후 로컬 자동 검사 260개 PASS, 실패 0개. Windows x64 릴리스 빌드 PASS · 미게시.** `main`의 `c52c6d28` 위에 기존 Hotfix 2·3과 반디집 버전 비교 수정을 보존했습니다. 화면 버전은 `v0.3.1 HF3`, 패키지와 EXE의 내부 버전은 `0.3.1`입니다.

### 같은 버전의 빌드 구분

| 검증 시점 | Rust | UI·배포 | 별도 외부 연동 | 통과 합계 | EXE 바이트 |
| --- | ---: | ---: | --- | ---: | ---: |
| 초기 v0.3.1 기록 | 153 | 72 | 11 PASS | 236 | 19,178,496 |
| Hotfix 1 독립 검증 | 160 | 77 | 11 NOT TESTED | 237 | 19,181,056 |
| Hotfix 2 로컬 실측 | 162 | 81 | 11 NOT TESTED | 243 | 19,180,544 |
| Hotfix 3 표시 변경 전 | 163 | 83 | 11 NOT TESTED | 246 | 19,181,056 |
| Hotfix 3 표시 변경 후 | 164 | 83 | 11 NOT TESTED | 247 | 19,160,576 |
| HF3 WinGet 버전 비교 수정 | 166 | 84 | 11 NOT TESTED | 250 | 19,162,624 |
| HF3 HWMonitor Free 및 이용 조건 안내 | 169 | 90 | 11 NOT TESTED | 259 | 19,228,160 |
| **HF3 Rust 고지 제목 중복 수정** | **169** | **91** | **11 NOT TESTED** | **260** | **19,228,160** |

초기 236개에만 별도 외부 연동 11개가 포함됩니다. Hotfix 1은 독립 검증 인계 수치이며 Hotfix 2 착수 전에도 Rust 160개와 UI·배포 77개 통과를 확인했습니다. 이후 로컬 검사 합계에서 외부 연동, 독립 환경 시험, 반복·보조 검사와 빌드는 제외했습니다. Hotfix 1과 표시 변경 전 Hotfix 3은 버전과 파일 크기가 같아 SHA-256으로 구분합니다.

| 빌드 | SHA-256 |
| --- | --- |
| 초기 v0.3.1 | `48DA9C977C099A528BE144C59DFB3F1FABEB7E5B5C8289834F0515B7728E1CA2` |
| Hotfix 1 | `4E533A732FFF9B6F3498DA9D36C5FCCA7D23CD9FE03703D6FE04F8A537086542` |
| Hotfix 2 | `9AA4D5AB9976E0587F83157AB8B66B2D60AFC9937A5D0041A84C2E9D29FE60F1` |
| Hotfix 3 표시 변경 전 | `F5D3E4B1429FCF6C2EC66D359E8B5B2EAEA6CD877DD29D8DB4C4F540C5DD6A1D` |
| Hotfix 3 표시 변경 후 | `3619AFC10735A2F281B9E36046B1D84E99E3B9F0D153907BE09DED914539D538` |
| HF3 WinGet 버전 비교 수정 | `2C0D5B8B859F4EA2E79A63891028051CD0295FA946A75EDA26A6949F6F07C806` |
| HF3 HWMonitor Free 및 이용 조건 안내 | `5E065B9876E3ECC784B02B2A6906706DFAC0C00B86B9120E530718AB8F9C0EBF` |
| HF3 Rust 고지 제목 중복 수정 | `B64133A77F07802F3E909CAB2BEB4C111543FD3C4C066CEC19BE0E8EFBF62E3A` |

### HF3 Rust 고지 제목 중복 수정

- **원인과 수정**　[고지 생성기](../ui/scripts/notices.mjs)가 `COPYRIGHT-library.html`의 `<head>` 안에 있는 `<title>`과 본문의 `<h1>`을 함께 추출했습니다. 이제 `<body>`에서만 고지를 읽습니다. [재생성한 고지 JSON](../assets/toolchain-notices.json)은 중복 제목 한 줄을 제외하고 이전 파일과 바이트 단위로 일치합니다. Rust 고지 208개 구간과 저작권·라이선스 본문을 모두 유지했습니다.
- **회귀 검사**　[제목과 저작권 문구 검사](../ui/scripts/notices.test.mjs)는 수정 전 제목이 2회 나타나 실패했고 수정 후 1회로 통과했습니다. 직전 259개에 이 검사 1개를 추가해 **Rust 169개 PASS · UI 91개 PASS · 전체 260개 PASS**입니다. 외부 연동 11개와 [독립 환경 시험 20건](E2E_PLAN.md)은 미실행(NOT TESTED)이며 합계에서 제외했습니다.
- **빌드 및 화면 확인**　고지 JSON 일치 검사, 포맷·Clippy·타입 검사와 Windows x64 릴리스 빌드를 통과했습니다. 루트와 릴리스 EXE는 각각 19,228,160바이트로 서로 일치합니다. 직전 빌드와 크기가 같으므로 위 표의 SHA-256으로 구분합니다. 새 EXE를 직접 실행해 앱 정보에서 제목이 한 번만 표시되고 바로 아래에 목차와 본문이 이어지는 것을 확인했습니다.

### HF3 HWMonitor Free 및 이용 조건 안내

- **기준선**　보관한 원본 139개 파일과 초기 EXE 해시를 대조했습니다. 내장 16종 또는 설치 경로가 이미 제거·제한된 변경은 발견되지 않았습니다. 이전 조사 자료도 보존했습니다. 원본의 250개 검사에 Rust 3개와 UI·배포 6개가 추가됐습니다.
- **교체 전후**　교체 전에는 `CPUID.HWMonitor` 대상으로 작성한 Rust 검사 2개가 실패했습니다. 교체 후 통과했습니다. 내장 목록은 HWiNFO 한 항목만 교체했습니다. 기본 필수 6종, PC 점검 5종, 개별 선택 5종, 일괄 대상 11종입니다. 무료판의 모의 설치·업데이트, PRO와의 구분, 반디집 상위 버전 건너뛰기, 기존 재시도·동의 경로를 확인했습니다.
- **이용 조건**　16종의 [공식 주소](../assets/utility-terms.json)와 내장 ID를 대조했습니다. Rust는 등록된 ID에 해당하는 고정 HTTPS 주소를 사용하며 외부 URL·미등록 ID·유료판 ID를 거부합니다. 모의 IPC로 약관 열기가 동의나 설치로 이어지지 않음을 확인했습니다. 사용자 추가 앱의 설치·동의 절차는 바꾸지 않았습니다.
- **고지**　[의존성 588개](dependency-licenses.csv)의 확인 수준을 구분했습니다. `npm --prefix ui run notices -- --check`로 앱 고지 258개와 표준 라이브러리·빌드 도구 고지 18개를 대조했습니다. 다하고래의 MIT 원문은 별도로 표시합니다. [라이선스 검토와 남은 확인 사항](../docs/THIRD_PARTY.md)을 참고하세요. 공개 원문 확인과 라이선스 관련 링크 점검은 자동 검사 수에 포함하지 않았습니다.
- **화면**　`npm --prefix ui run samples`로 모의 카탈로그·React 화면과 두 프리셋의 작업 확인창을 580×480 및 960×640에서 렌더링했습니다. 실설치와 실제 Windows 앱 조작은 하지 않았습니다.
- **빌드와 배포 검사**　`.\build.cmd test`와 `.\build.cmd` PASS. rustfmt·Clippy·Prettier·TypeScript·Vite를 포함합니다. 루트와 릴리스 PE x64는 바이트 단위로 일치하며 파일·제품 버전은 `0.3.1`입니다. 직전 빌드보다 65,536바이트 증가했습니다. EXE에서 HTML 제목, HWMonitor Free, 16종의 링크와 MIT 원문을 확인하고 압축을 푼 JS 3개·CSS·글꼴·배경을 UI 빌드와 각각 대조했습니다. 기존 배포 경로·심볼 문자열 검사도 통과했습니다.
- **NOT TESTED**　외부 연동 11개와 [독립 환경 시험 20건](E2E_PLAN.md)은 미실행입니다. 실제 앱 설치·제거·업데이트, Windows 설정 변경, 재부팅, 클립보드 쓰기, 고객 PC 인도 시험은 하지 않았습니다.

### HF3 WinGet 버전 비교 수정

- **수정 전 관찰**　Windows에 등록된 반디집은 8.03, 당시 로컬 WinGet 목록은 8.02였습니다. 반디집의 `show`와 `list`는 성공했고 설치·업데이트 호출은 없었습니다. 같은 입력으로 재현한 Rust 테스트 2개에서 상태는 `Unknown`, 큐 결과는 `Failed`로 나타났습니다.
- **수정 후 모의 검사**　반디집은 `Installed`로 확인하고 설치기를 호출하지 않은 채 `Skipped`로 처리합니다. CPU-Z, GPU-Z, HWiNFO가 이어서 성공한 모의 화면은 **완료 3 · 실패 0 · 이미 설치됨 1**입니다. 재시도 대상은 없으며 업데이트 전용 큐에서도 건너뜁니다. 숫자 비교, 뒤쪽 0, 낮은 후보 버전, 실제 상위 후보, 불확실한 버전, 설치 후 검증 조건을 함께 확인했습니다.
- **로컬 빌드**　`.\build.cmd test`와 `.\build.cmd` PASS. 이전 247개와 신규 Rust 2개·UI 1개가 통과했습니다. 루트와 릴리스 EXE 바이트, 파일·제품 버전 `0.3.1`, 내장 HTML 제목과 자산 5개를 대조했습니다. 실설치·업데이트는 수행하지 않았으며 외부 연동 11개와 독립 환경 시험 20건은 NOT TESTED입니다.

### HF3 버전 표시 검증

- [표시용 버전](../assets/display-version.txt)을 창 제목, HTML, 앱 로고 옆 배지, 정보 화면, 출고 카드에 공통 적용했습니다. `.\build.cmd test`에서 기존 246개와 창 생성 전 Tauri 제목·패키지 버전 검사 1개가 통과했습니다.
- `npm --prefix ui run samples`로 모의 PC의 [화면](../docs/screenshots/)과 [PNG](shipping-card-sample.png)·[텍스트](shipping-card-sample.txt)·[JSON](shipping-card-sample.json)을 갱신했습니다. 화면 폭 580·960·1200px에서 버전 배지가 잘리지 않았고 라이트·다크 테마의 PNG가 일치했습니다.
- `npm --prefix ui run release`와 배포 검사를 통과했습니다. 루트와 릴리스 EXE의 전체 바이트가 일치하고 FileVersion·ProductVersion은 모두 `0.3.1`입니다. 내장 HTML 제목은 `다하고래 v0.3.1 HF3`이며 내장 자산 5개가 `ui/dist/assets`와 일치합니다. 기존 실행 창을 유지한 채 파일을 교체해 새 EXE의 실제 창은 확인하지 않았습니다. 외부 연동 11개와 독립 환경 시험 20건은 NOT TESTED입니다.

### 표시 변경 전 Hotfix 3 패치와 전후 비교

`Dahagorae-HF2-review.patch` 원본은 8,481바이트이며 SHA-256은 `E8186C08B67D14027EFA876EB30F629E476D986D119C79D69350640262EC8EE0`입니다. `git -c core.autocrlf=false apply --check --whitespace=error` 통과 후 테스트 두 파일, 구현 두 파일 순서로 적용했습니다. 역방향 적용 가능 여부만 검사하고, 시작 시점 사본과 패치에서 재구성한 네 파일을 최종 파일과 바이트 단위로 대조했습니다. 모두 일치하며 LF를 유지했습니다.

| 모의 입력 또는 동작 | Hotfix 2에 테스트만 추가 | Hotfix 3 |
| --- | --- | --- |
| GTX 1060 6GB·3GB 두 장, DXGI·WMI 양쪽 용량 표기 일부 누락 | FAIL · 정상 118조합, 거짓 `GpuMemoryLabelMismatch` 10조합 | PASS · 128조합 모두 정상, 거짓 경고 0건. GPU 두 장과 각 전용 메모리 유지 |
| 한 장의 DXGI 6GB와 WMI 3GB 명시 충돌 | PASS · 경고 1건 | PASS · 경고 1건과 카드의 양쪽 용량 표기 유지 |
| 6개 업데이트 선택 → `Steam` 검색 → 비활성 `기본 필수 +0개` | FAIL · 검색어가 빈 문자열로 초기화 | PASS · `Steam`과 선택 유지. 확인창과 모의 IPC 모두 같은 6개 ID, `updates` |
| 반디집 업데이트 선택 → 기본 필수 추가 → Steam 해제 | PASS · 반디집만 `updates`로 요청하고 실패 후 재시도 버튼 표시 | PASS · 첫 요청과 재시도 모두 `Bandisoft.Bandizip` 단독 `updates`. 재시도에 기존 작업 번호 1 전달. 나머지 4개는 대기, Steam은 해제 유지 |

GPU는 각 출처의 용량 표기 4가지와 순서 2가지, WMI 접두사 유무를 조합했습니다. `4 × 2 × 4 × 2 × 2 = 128`조합을 Rust 테스트 **1개**로 셌습니다. 두 출처 모두 용량이 없는 이름끼리 먼저 묶지 않도록, 양쪽 용량이 일치하는 짝과 한쪽에만 용량이 있는 짝을 우선합니다.

실제 설치 없이 모의 IPC에서 ID·모드·재시도 번호까지 별도로 확인했습니다. 보조 검사 재실행 중 캐시로 인해 검사 모듈을 새로 읽었는지 확인하는 단계가 한 번 실패했습니다. 임시 캐시를 분리하고 캐시를 끈 재검사에서 두 동작이 통과했습니다. 이 보조 검사는 정식 UI 83개에 합산하지 않았습니다.

### 표시 변경 전 Hotfix 3 검사와 로컬 산출물

- `.\build.cmd preflight` 및 `.\build.cmd test` PASS. rustfmt, `cargo test --workspace --all-targets --locked`, Clippy 경고 오류 처리, Prettier, Vitest, `tsc --noEmit`, Vite 빌드를 확인했습니다. `cargo test --workspace --locked` 재실행도 163개 통과, 11개 제외, 문서 테스트 0개였습니다.
- `.\build.cmd` PASS. 루트 `Dahagorae.exe`와 `target/release/Dahagorae.exe`의 전체 바이트, FileVersion·ProductVersion `0.3.1`이 일치했습니다. Hotfix 2보다 512바이트 증가했습니다. 원본은 `.build/v031-hf3-qa/hotfix-2/Dahagorae.exe`에 보관하고 위 Hotfix 2 해시와 대조했습니다.
- [배포 검사](../ui/scripts/check-release.mjs) PASS. Windows x64 GUI, 미서명. COFF 심볼·CodeView와 검사 대상 16종 문자열(ASCII·UTF-16LE) 검출 0건. EXE 안의 JavaScript 2개, CSS, 글꼴, PNG를 압축 해제해 `ui/dist`의 5개 파일과 바이트 단위로 대조했습니다. 시작 HTML의 구조·속성·제목과 최신 진입 파일 `index-Blby-SKt.js` 참조도 일치했습니다.
- 패치 범위는 `crates/core/src/hardware.rs`, `crates/core/tests/assessment.rs`, `ui/src/UtilityCenter.tsx`, `ui/tests/workflows.test.tsx`입니다. 이외에는 이 기록과 [변경 내역](../docs/releases/v0.3.1.md), [시험 계획](E2E_PLAN.md)의 10·18번 세부 절차를 갱신했습니다.
- 외부 연동 11개 NOT TESTED. 독립 환경 20건은 기존 BLOCKED 11건·NOT TESTED 9건을 유지합니다. 배포 EXE 실행, 실물 GPU, 실제 설치·업데이트와 재시도 시험은 수행하지 않았습니다.

---

## Hotfix 2 · 2026년 12월 21일

**로컬 회귀 검사와 Windows x64 빌드 PASS · 미게시.** `main`의 HEAD는 공개 v0.3.0인 `c52c6d28`입니다. 이번 기준은 그 위에 Hotfix 1까지 적용한 작업 트리입니다. 시작 당시 수정 51개와 미추적 16개가 있었습니다. 추적·미추적 파일 138개의 시작 시점 해시를 보존하고 루트 EXE도 별도 복사해 SHA-256을 대조했습니다.

### 수정 전 재현과 수정 후 회귀

Hotfix 1 소스에 회귀 테스트를 먼저 추가했습니다. GPU 순서 검사 1개와 모의 IPC 검사 2개에서 수정 전 FAIL을 확인했습니다. 최종 UI 테스트에도 보존한 Hotfix 1 모듈 두 개를 메모리에서 다시 연결해 두 요청 모두 잘못된 ID 또는 모드에서 실패하는지 확인했습니다. 아래 GPU 입력과 설치 상태는 모의 데이터입니다.

| 조건 | 수정 전 FAIL | 수정 후 PASS |
| --- | --- | --- |
| GTX 1060 6GB·3GB 두 장, DXGI 2순서 × WMI 6순서 | DXGI가 6→3이면 WMI 무표기→6, 3→6이면 무표기→3에서 두 번째 GPU에 `GpuMemoryLabelMismatch` 발생. 12개 중 2개 실패 | 이름이 같은 행과 명시 용량까지 같은 별칭부터 일대일로 배정. 12개 모두 GPU 2개, 부품 경고 0건, 검수·카드 정상 판정. 단일 모델 자동 조회는 보류 |
| 표시된 업데이트 6개 선택 후 비활성 기본 필수 +0개 클릭 | ID가 같아도 6개 전부 `ensure`로 요청 | 선택 출처 유지. 버튼·확인창 모두 업데이트 전용, 같은 6개 ID를 `updates`로 한 번만 요청 |
| 카카오톡 수동 선택 후 반디집 일괄 업데이트 실패, 두 앱 모두 유지 | `Bandisoft.Bandizip` 단독 `updates` 이후 `Kakao.KakaoTalk`과 `Bandisoft.Bandizip`을 함께 `ensure`로 요청 | 두 작업을 별도 확인. 카카오톡만 `ensure`, 반디집만 `updates`. 어느 쪽부터 시작해도 다른 작업은 별도 동의 전까지 실행되지 않음 |

- **GPU 경계 조건**　DXGI 6GB 한 장과 WMI 3GB 한 행이 실제로 충돌하는 입력은 경고 1건과 양쪽 표기를 유지합니다. 동일 모델 두 장, AMD, 미확인 장치 보존과 자동 조회의 단일 모델 조건도 회귀 검사에 포함했습니다.
- **실행 직전 재조회**　모의 IPC의 ID·모드·재시도 번호를 검사했습니다. 별도로 Rust `Queue::run`에 모의 포트를 연결해 업데이트 실패 후 재시도와 수동 설치를 실행했습니다. 두 앱 모두 `Missing`일 때 반디집은 `Skip`으로 설치 호출 0회, 카카오톡은 `Run(Install)`로 모의 설치 호출 1회였습니다. 기존 Rust 설치 판정과 IPC 형식은 유지했습니다.
- **재시도와 동의**　반디집부터 재시도하거나 카카오톡을 해제하면 이전 작업 번호로 연결됩니다. 카카오톡부터 별도 작업을 실행하면 반디집은 새 업데이트 전용 작업으로 남고 이전 오류를 작업 내역에서 볼 수 있습니다. 재부팅 안내, 취소 후 재동의, 중복 클릭, 프리셋 일부 중복과 해제, 직접 체크 해제 후 재선택을 검사했습니다.

### 실행 명령과 산출물

다음 두 명령으로 문제를 재현했습니다. 수정 전에는 세 테스트 모두 FAIL, 수정 후에는 모두 PASS입니다. Rust의 미설치 분기 단독 검사 `cargo test --locked -p dahagorae-core --test utility missing_at_execution`은 수정 전에도 PASS였습니다. 잘못된 요청은 UI에서 만들어졌습니다.

```powershell
cargo test --locked -p dahagorae-core --test assessment mixed_gtx_1060 -- --nocapture
npm.cmd --prefix ui test -- tests/workflows.test.tsx -t "inactive zero-add|pending manual install"
```

| 실행 | 결과 |
| --- | --- |
| `.\build.cmd preflight` | PASS · Rust·Cargo 1.100.1, MSVC x64 14.51.36231, Node.js 26.15.0, npm 11.21.3 |
| `.\build.cmd test` | PASS · `cargo fmt --all --check`, `cargo test --workspace --all-targets --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, Prettier, Vitest, `tsc --noEmit`, Vite |
| `cargo test --workspace --locked` | PASS · 같은 162개 재확인, 문서 테스트 0개, 외부 연동 11개 제외 |
| `.\build.cmd` | PASS · 프로젝트 Tauri CLI, Cargo 잠금 파일, 번들 없는 Windows x64 GUI EXE |
| EXE 전체 바이트·파일 속성·SHA-256·[배포 검사](../ui/scripts/check-release.mjs) | PASS · 두 파일의 FileVersion·ProductVersion 모두 `0.3.1`. COFF 심볼·CodeView와 검사 대상 16종 문자열(ASCII·UTF-16LE) 검출 0건. 재검사 시 추가 치환 0건 |
| [독립 환경 시험](E2E_PLAN.md) | 20건 중 BLOCKED 11건, NOT TESTED 9건. 기존 10·18번의 하위 절차를 보강했고 실행 상태는 유지 |

`Dahagorae.exe`와 `target/release/Dahagorae.exe`는 전체 바이트가 같습니다. Hotfix 1보다 512바이트 작습니다. EXE에서 압축된 JS 2개를 꺼내 `ui/dist`와 대조하고 시작 HTML이 새 진입 파일을 참조하는지 확인했습니다. 새 EXE 실행, 실물 혼합 GPU, 외부 연동, 실제 설치·업데이트·설정 변경·재부팅·클립보드 쓰기·외부 전송은 수행하지 않았습니다.

Hotfix 2에서 제품 코드는 `crates/core/src/hardware.rs`, `ui/src/appSelection.ts`, `ui/src/UtilityCenter.tsx` 세 곳만 바뀌었습니다. 회귀 사례는 `crates/core/tests/assessment.rs`, `crates/core/tests/utility.rs`, `ui/tests/workflows.test.tsx`에 포함했습니다. 새 의존성은 없습니다.

---

## 초기 v0.3.1 검증 기록

아래 A~H는 초기 v0.3.1 기록입니다. 당시 외부 연동, 단독 실행, EXE 해시와 독립 환경 시험 집계는 해당 빌드에만 적용됩니다.

## A. 작업 기준과 결론

**구현·로컬 검증 완료, 클린 Windows 실사용 시험 대기, 미게시.** 2026년 12월 21일 개발 PC에서 확인했습니다. 실제 설치·업데이트·권한 승인·설정 쓰기·재부팅·클립보드 쓰기와 메시지 전송은 수행하지 않았습니다.

- 시작 시 `main`, 로컬 `origin/main`, `v0.3.0^{}` 모두 `c52c6d28cd14dc4e1e99ea158f54c8668260e3a6`이었습니다. 태그와 차이 및 미커밋 변경은 0건이었습니다. 적용되는 `AGENTS.md`가 없어 [빌드 스크립트](../build.cmd), 기존 가이드와 검증 이력을 기준으로 했습니다.
- 기존 루트 EXE를 별도 보존하고 공개 v0.3.0 해시와 일치를 확인했습니다. 기존 사용자 백업·설정, 원격 저장소·태그·공개 Release를 변경하지 않았습니다. 수정분은 로컬 작업 트리에 있습니다.
- Rust·Cargo 1.100.1, MSVC x64 14.51.36231, Node.js 26.15.0, npm 11.21.3을 사용했습니다. 전역 `cargo tauri`가 설치되지 않은 환경에서 기존 릴리스 스크립트가 지정한 프로젝트의 Tauri v2 CLI를 사용했습니다.

## B. 문제별 해결 결과

| 문제 | 기존 원인 | 변경 | 검증 방법 | 결과 |
| --- | --- | --- | --- | --- |
| 기본 설정이 정상일 때 누락되는 경고 | 부품의 `note` 문자열은 검수 7개 집계와 카드에서 빠짐 | Rust에서 부품·대상·코드·등급·공유 문구·확인 방법을 관리하고 동일 대상·코드의 중복을 제거 | 모의 부품 조합, 카드와 보고서 구조 대조, UI·Canvas 검사 | PASS |
| 불완전한 메모리 조회와 잘못된 채널 해석 | 수량·일부 값만 비교하고 채널로 표기 | 완전한 합계만 설치량과 대조, 홀수 모듈 확인 권장, 부족한 값과 확인된 차이를 구분 | 1·2·3·4개, 용량·속도 차이, 일부 조회, 합산 범위 초과, 반올림 경계 | PASS |
| GPU와 다른 부품의 누락 | 모델·VRAM과 조회 실패가 요약에 반영되지 않음 | 기본 어댑터, GPU 미확인·공유 메모리, CPU·보드·BIOS·디스크 누락을 분리하고 확인된 대체 출처 사용 | 장치 표기 차이, 동일 GPU 2개, 내장+외장, 일부 미확인, 출처 오류 모의 입력 | PASS |
| 카드에 검사 범위와 근거 부족 | 요약 숫자만 전달, 감지 일시·버전 부재 | 화면·카드·텍스트가 같은 `Assessment`를 사용. 장치별 원문은 제외하고 주사율·오류 유형 등 공유 가능한 근거 표시 | [실제 렌더링 예시](shipping-card-sample.png)와 [텍스트](shipping-card-sample.txt), Windows DIB·UTF-16 메모리 변환 | PASS |
| 다시 감지하면 메모가 사라짐 | 감지 세대가 바뀌며 미리보기와 초안이 함께 초기화 | 세션에서 초안을 따로 유지. 비우기는 감지 성공 때만 반영. 이전 세대·감지나 복사 중 중복 작업 차단 | 유지·비우기·취소·실패·역순 응답·복사 경합 모의 IPC | PASS |
| 재시도로 이전 성공·오류·재부팅 안내 소실 | 새 대기열이 기존 결과 전체를 교체 | 작업·시도별 로그와 앱별 최신 상태 분리. 최초 대상을 기준으로 최종 집계 | 6개 중 5개 성공, 1개 실패 후 재시도, 반복 재시도와 새 작업·과거 기록 확인 | PASS |
| 시간 초과를 사용자 취소처럼 표시 | 실행 제한과 후속 중단을 구분하지 않음 | 사용자 취소, 승인 거부, 시간 초과, 완료 미확인, 중단을 구분. 외부 설치 종료·버전 재조회 전 중복 차단 | 공통 대기 함수의 시험 제한을 0초로 설정하고 지연 종료를 모의. 실시간 30분 대기는 미실행 | PASS |
| 화면 상태에 따라 달라지는 일괄 작업 | 접힘과 검색으로 좁힌 목록을 실행 정책과 혼용 | 전체 카탈로그에서 기본·점검 11종만 일괄 업데이트. 화면 선택과 수동 동의는 별도 처리 | 필터·접힘·검색·사용자 앱·이음오피스·실제 확인창 대상 모의 검사 | PASS |
| README와 프로그램 출력 차이 | 문서에 별도 예시와 단위를 수기 작성 | Rust 카드·내장 카탈로그·React·Canvas를 실행해 예시 생성. WMI 설정 속도는 MHz, 저장 방식은 SSD/HDD/미확인 | [샘플 재생성](../docs/screenshots/README.md), JSON과 텍스트 일치 테스트 | PASS |

**종합 판정**　경고 → 미확인 → 확인 권장 → 안내 → 정상 순으로 가장 높은 상태를 선택합니다. 경고·미확인·확인 권장 중 하나라도 있으면 **출고 전 확인 필요**입니다. 안내만 있으면 **안내 사항 있음**, 모두 정상일 때만 **점검 범위 내 특이사항 없음**입니다. 기본 설정 개수와 부품 문제 건수를 더하지 않습니다. 온도·부하·안정성 시험은 범위에 없습니다.

## C. 외부 리뷰 재현

동일한 모의 입력으로 수정 전과 수정 후의 Rust 검수 모듈과 텍스트 카드 생성기를 직접 실행했습니다. 실기기 구성을 바꾸지 않았습니다. [입력](../crates/core/tests/common/mod.rs) · [회귀 검사](../crates/core/tests/assessment.rs)

| 조건 | v0.3.0에서 재현한 결과 | v0.3.1 기본 설정 | v0.3.1 부품과 종합 결과 | 판정 |
| --- | --- | --- | --- | --- |
| 16 GiB × 2, 설치량 32 GiB | 정상 7 | 정상 7 | 부품 특이사항 없음, 점검 범위 내 특이사항 없음 | PASS |
| 설치 64 GiB, 모듈 합계 32 GiB | 정상 7, 내부 부품 경고만 존재 | 정상 7 | 두 용량 표시, 경고 1건, 출고 전 확인 필요 | PASS |
| GPU 모델과 VRAM 미확인 | 정상 7, 내부 안내만 존재 | 정상 7 | 모델 미확인 1건, VRAM 값도 미확인, 출고 전 확인 필요 | PASS |
| 16 GiB × 3, 동일 속도 | 정상 7 | 정상 6, 확인 권장 1 | 구성·채널 모드 확인 권장, 출고 전 확인 필요 | PASS |
| 144 Hz 지원, 현재 60 Hz | 정상 6, 확인 권장 1 | 정상 6, 확인 권장 1 | 현재·최대 값 표시, 출고 전 확인 필요 | PASS |

## D. 검사 결과

먼저 원본 태그에서 `.\build.cmd test`를 실행해 Rust 127개와 UI·배포 52개 통과를 확인했습니다. [기존 기록](v0.3.0.md)의 실환경 검사 7개는 이번 결과에 합산하지 않았습니다.

| 구분 | 전체 | 통과 | 실패 | 미실행 | 상태와 범위 |
| --- | ---: | ---: | ---: | ---: | --- |
| Rust 기본 자동 검사 | 153 | 153 | 0 | 0 | PASS · Tauri 8, Core 91, Windows 어댑터 54 |
| TypeScript·React·배포 Vitest | 72 | 72 | 0 | 0 | PASS · 워크플로 66, 카드·배포 6 |
| 별도 외부 연동 | 11 | 11 | 0 | 0 | PASS · 기본 실행에서 제외되는 11개를 따로 실행 |
| **위 세 묶음** | **236** | **236** | **0** | **0** | **PASS** · 반복 실행은 한 번만 집계 |
| rustfmt·Clippy·Prettier·TypeScript·Vite·Tauri | 6 | 6 | 0 | 0 | PASS · 빌드와 코드 품질 관문 |
| 읽기 전용 사양·앱 조회 | 2 | 2 | 0 | 0 | PASS · 아래에 미확인 상태 별도 기록 |
| 예제 렌더링 | 1 | 1 | 0 | 0 | PASS · 모의 데이터, Chromium 환경 |
| 프로젝트 외부 단독 실행 | 2 | 2 | 0 | 0 | PASS · 개발 PC에서 첫 실행과 재실행 |
| 독립 환경 필수 조건 부족 | 9 | 0 | 0 | 9 | BLOCKED · 승인된 설치·설정·메신저 시험 환경 필요 |
| 독립 환경 미실행 | 7 | 0 | 0 | 7 | NOT TESTED · 클린 OS 기준, 위 개발 PC 확인과 구분 |

### 실행 명령

```powershell
.\build.cmd preflight
.\build.cmd test
cargo test --workspace --locked
cargo test --locked -p dahagorae-core --test assessment external_review -- --nocapture
cargo test --locked -p win-adapter --lib -- --ignored --test-threads=1
cargo run --quiet --locked -p win-adapter --example inspect
cargo run --quiet --locked -p win-adapter --example catalog
npm --prefix ui run samples
.\build.cmd
```

- `.\build.cmd test`에는 `cargo fmt --all --check`, `cargo test --workspace --all-targets --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, Prettier, Vitest, `tsc --noEmit`과 Vite 빌드가 포함됩니다. 별도 `cargo test --workspace --locked`도 같은 153개가 통과했습니다. 문서 테스트는 정의된 사례 0개입니다.
- 외부 연동 11개는 NVIDIA 조회 4개, 등록·버전 읽기 3개, 이음오피스 해시, Microsoft 포터블 서명·임시 준비, 반디소프트 WinGet 다운로드, 공식 서명 검증 드라이런 각 1개입니다. 실제 GPU 입력과 모의 GPU 입력을 구분합니다. 이 결과가 80종 전부를 물리 장치로 시험했다는 뜻은 아닙니다.
- 사양과 카탈로그를 읽기 전용으로 확인했습니다. 이 사본에서는 개별 PC의 상태와 설정값을 생략했습니다.
- 모의 입력으로 실제 React 화면 3종과 좁은 화면 4종 × 2크기(580×480, 960×640)를 생성했습니다. 가로 넘침과 미리보기 이미지 로드를 검사했습니다. 텍스트 폭을 크게 잡은 Canvas 모의 테스트로 겹침·영역 초과·내용 누락을 검사하고, 실제 브라우저에서 일반·긴 이미지 모두 라이트/다크 내보내기 바이트가 일치했습니다. 긴 입력은 GPU 2개, 디스크 3개, 메모리 8개, 경고·미확인 총 7건, 한글·영문과 줄바꿈을 포함한 160자 메모입니다. 초과 입력에서는 텍스트 복사 대안을 유지합니다.
- 설치·검수 모의 검사와 독립 환경 실물 시험은 별개입니다. 운영체제나 외부 앱이 실제 클립보드 형식을 수용하는지는 검증하지 않았습니다.

### 검토 과정에서 실패하고 다시 확인한 항목

- v0.3.0에서 메모 초기화를 기대하던 테스트를 사용자 선택과 감지 성공 여부가 결정하는 검사로 바꿨습니다. 기존 메모 필터·버전 조회·서명·권한 검사는 계속 실행합니다. 모듈 수가 홀수일 때, 일부 정보가 없을 때와 개별 앱 선택도 변경된 요구사항을 검사합니다.
- 처음 추가한 문서 JSON과 TypeScript 타입의 범위·빈 필드 표현 차이, 과거 작업과 현재 작업의 보류 목록 타입 차이는 타입 검사에서 찾아 수정했습니다. PNG 미리보기 준비 전에 종료되던 화면 검사도 실제 로드를 기다리도록 고쳤습니다.
- 2차 검토로 GPU 별칭이 다른 무명 행까지 숨기는 경우, 반대 방향 중복, 한국어 조사가 붙은 식별자, 3개 모듈 표기, 조회 종료 뒤 도착한 이벤트, 재부팅과 시간 초과가 겹칠 때의 안내 순서를 재현했습니다. 회귀 검사로 수정 전 실패와 수정 후 통과를 확인했습니다.
- 미확정 설치가 있는 경우에는 모든 설치 창을 확인한 뒤 재부팅해야 하므로 기존 재부팅 문구 검사를 새 안내와 자동 재부팅 금지까지 대조하도록 갱신했습니다. 지연 종료 코드는 설치 시도별로 한 번만 보존합니다. 0초 모의 제한 후 3010과 WinGet 재부팅 코드가 도착하는 경우에도 조회·새 작업에서 안내를 유지하며, 코드만으로 완료 처리하지 않습니다.

## E. 변경 파일

### 수정 50개

- **버전과 잠금 파일**　[Cargo.lock](../Cargo.lock) · [Cargo.toml](../Cargo.toml) · [src-tauri/tauri.conf.json](../src-tauri/tauri.conf.json) · [ui/index.html](../ui/index.html) · [ui/package-lock.json](../ui/package-lock.json) · [ui/package.json](../ui/package.json)
- **사양과 판정**　[crates/core/src/drivers.rs](../crates/core/src/drivers.rs) · [crates/core/src/hardware.rs](../crates/core/src/hardware.rs) · [crates/core/src/lib.rs](../crates/core/src/lib.rs) · [crates/core/src/privacy.rs](../crates/core/src/privacy.rs) · [crates/core/src/quality.rs](../crates/core/src/quality.rs) · [crates/core/src/shipping.rs](../crates/core/src/shipping.rs)
- **설치와 Windows 연동**　[crates/core/src/utility.rs](../crates/core/src/utility.rs) · [crates/core/tests/utility.rs](../crates/core/tests/utility.rs) · [crates/win-adapter/src/admin.rs](../crates/win-adapter/src/admin.rs) · [crates/win-adapter/src/clipboard.rs](../crates/win-adapter/src/clipboard.rs) · [crates/win-adapter/src/installer.rs](../crates/win-adapter/src/installer.rs) · [crates/win-adapter/src/office.rs](../crates/win-adapter/src/office.rs) · [crates/win-adapter/src/utilities.rs](../crates/win-adapter/src/utilities.rs) · [crates/win-adapter/src/winget.rs](../crates/win-adapter/src/winget.rs) · [crates/win-adapter/src/winget/bandisoft.rs](../crates/win-adapter/src/winget/bandisoft.rs) · [crates/win-adapter/src/winget/bandisoft/tests.rs](../crates/win-adapter/src/winget/bandisoft/tests.rs) · [crates/win-adapter/src/winget/diagnostics.rs](../crates/win-adapter/src/winget/diagnostics.rs) · [src-tauri/src/commands.rs](../src-tauri/src/commands.rs)
- **앱 화면과 상태**　[ui/src/About.tsx](../ui/src/About.tsx) · [ui/src/App.tsx](../ui/src/App.tsx) · [ui/src/Inspection.tsx](../ui/src/Inspection.tsx) · [ui/src/Shipping.tsx](../ui/src/Shipping.tsx) · [ui/src/UtilityCenter.tsx](../ui/src/UtilityCenter.tsx) · [ui/src/UtilityQueue.tsx](../ui/src/UtilityQueue.tsx) · [ui/src/appSelection.ts](../ui/src/appSelection.ts) · [ui/src/bridge.ts](../ui/src/bridge.ts) · [ui/src/cardImage.ts](../ui/src/cardImage.ts) · [ui/src/controller.ts](../ui/src/controller.ts) · [ui/src/model.ts](../ui/src/model.ts) · [ui/src/styles.css](../ui/src/styles.css) · [ui/src/utility.css](../ui/src/utility.css) · [ui/src/work.css](../ui/src/work.css)
- **회귀 검사와 예제**　[crates/core/tests/inspection.rs](../crates/core/tests/inspection.rs) · [ui/tests/cardImage.test.ts](../ui/tests/cardImage.test.ts) · [ui/tests/workflows.test.tsx](../ui/tests/workflows.test.tsx)
- **가이드와 검증 기록**　[README.md](../README.md) · [docs/THIRD_PARTY.md](../docs/THIRD_PARTY.md) · [docs/USAGE.md](../docs/USAGE.md) · [docs/screenshots/README.md](../docs/screenshots/README.md) · [verification/HISTORY.md](../verification/HISTORY.md) · [verification/RESULTS.md](../verification/RESULTS.md)
- **화면과 카드 예제**　[docs/screenshots/utility-center.png](../docs/screenshots/utility-center.png) · [verification/shipping-card-sample.png](../verification/shipping-card-sample.png) · [verification/shipping-card-sample.txt](../verification/shipping-card-sample.txt)

### 신규 16개

- **사양과 판정**　[crates/core/src/assessment.rs](../crates/core/src/assessment.rs)
- **앱 화면과 상태**　[ui/src/queueSession.ts](../ui/src/queueSession.ts)
- **회귀 검사와 예제**　[crates/core/examples/shipping_sample.rs](../crates/core/examples/shipping_sample.rs) · [crates/core/tests/assessment.rs](../crates/core/tests/assessment.rs) · [crates/core/tests/common/mod.rs](../crates/core/tests/common/mod.rs) · [ui/scripts/samples.mjs](../ui/scripts/samples.mjs) · [ui/tests/cardFixture.ts](../ui/tests/cardFixture.ts) · [ui/tests/sampleView.tsx](../ui/tests/sampleView.tsx) · [ui/tests/stressCard.ts](../ui/tests/stressCard.ts)
- **가이드와 검증 기록**　[docs/ROADMAP.md](../docs/ROADMAP.md) · [docs/releases/v0.3.1.md](../docs/releases/v0.3.1.md) · [verification/E2E_PLAN.md](../verification/E2E_PLAN.md) · [verification/v0.3.0.md](../verification/v0.3.0.md)
- **화면과 카드 예제**　[docs/screenshots/inspection.png](../docs/screenshots/inspection.png) · [docs/screenshots/work-history.png](../docs/screenshots/work-history.png) · [verification/shipping-card-sample.json](../verification/shipping-card-sample.json)

Cargo와 npm의 외부 의존성은 추가·삭제·갱신하지 않았습니다. 잠금 파일은 자체 패키지 버전만 변경했습니다. Windows 복원 지점의 앱 버전은 Cargo 패키지에서, 화면 버전은 UI 패키지에서 읽습니다. 이전 검증 보고서는 원본 그대로 [v0.3.0 기록](v0.3.0.md)으로 분리했습니다. 공개 릴리스 노트와 기존 공개 체크섬은 그대로입니다.

## F. Windows 배포 파일

| 항목 | v0.3.1에서 확인한 값 |
| --- | --- |
| 빌드 | `.\build.cmd` → 프로젝트 Tauri CLI `build --no-bundle`, Cargo 잠금 파일 적용, PASS |
| 파일 | `Dahagorae.exe` · `target/release/Dahagorae.exe`와 전체 바이트 동일 |
| 형식·버전 | Windows x64 GUI · FileVersion 및 ProductVersion `0.3.1` |
| 속성 | ProductName·CompanyName·FileDescription 모두 `다하고래`, LegalCopyright `© 다하고래`, OriginalFilename `Dahagorae.exe` |
| 크기 | 19,178,496바이트 · 공개 v0.3.0의 19,031,552바이트보다 146,944바이트 증가(+0.772%) |
| SHA-256 | `48DA9C977C099A528BE144C59DFB3F1FABEB7E5B5C8289834F0515B7728E1CA2` |
| 코드 서명 | NotSigned · 서명 없는 로컬 빌드 |

[배포 검사](../ui/scripts/check-release.mjs)는 루트 실행 파일에 다시 적용해 추가 치환 0건과 동일 바이트를 확인했습니다. 검사 대상 16개 문자열은 ASCII와 UTF-16LE 모두 0건이었습니다. 사용자 프로필·개발 경로·Cargo 캐시·rustup·컴파일러 경로·디버그 파일명·저장소 도메인이 포함됩니다. COFF 심볼과 CodeView 참조도 검출되지 않았습니다. 지정한 패턴에 한정된 결과입니다.

Tauri가 압축한 자산 중 실제 EXE에 포함된 데이터를 풀어 `ui/dist`와 대조했습니다. JS 2개, CSS, 배경 PNG, 글꼴 5개는 바이트가 일치했습니다. HTML은 Tauri 직렬화로 태그와 줄바꿈 표현이 달라 DOM 구조·속성·한글 제목·자산 참조를 비교해 일치했습니다. 비교 도중 문서 끝 줄바꿈과 PowerShell의 한글 파이프 인코딩 차이를 확인해 UTF-8로 재검사했습니다.

프로젝트 밖의 새 임시 폴더에 동일한 해시의 EXE 한 개만 복사했습니다. 분리된 WebView2 프로필로 실행·종료·재실행했고, 두 번 모두 **다하고래 v0.3.1** 창이 응답하고 정상 종료 코드 0을 반환했습니다. 종료 후 실행 폴더에는 EXE 한 개만 있었고 시험용 폴더는 정리했습니다. 공개 배포와 기존 Release 교체는 하지 않았습니다.

## G. 잔여 검증

- 실제 설치·업데이트·UAC·재부팅·설정 적용·백업 원복·클립보드 붙여넣기는 [독립 환경 기록지](E2E_PLAN.md)에서 수행합니다. 현재 개발 PC에서 타사 앱과 시스템 설정을 바꾸지 않았습니다.
- Windows 10·11 클린 이미지, WinGet 미준비·오프라인, 125%·150%·200% 배율, 저사양 PC와 물리적인 다중 GPU·부분 조회 사례는 추가 확인 대상입니다.
- [차기 로드맵](../docs/ROADMAP.md)에 프리셋 재구성, 표준 API 기반 추가 정보의 타당성 조사, 사용성 검증과 코드 서명 검토를 분리했습니다. 이번 버전에 해당 기능이나 상주 서비스는 추가하지 않았습니다.

## H. 실사용 관점의 최종 평가

| 우선순위 | 남은 위험 | 다음 확인 |
| --- | --- | --- |
| P0 · 출고 근거 | 실제 하드웨어와 펌웨어가 제공하는 정보는 누락되거나 서로 다를 수 있습니다. 모듈·속도 일치로 채널 모드나 안정성을 확정할 수 없습니다. | 출고 전 확인 필요이면 실물 슬롯, 장치 관리자, BIOS와 제조사 도구에서 근거를 다시 확인합니다. |
| P1 · 설치 중단 | 프로세스 종료 뒤에는 세션 이력·설치 보류가 사라집니다. 설치 프로그램이 자식 프로세스에 작업을 넘기면 대기 중인 프로세스와 실제 완료 시점이 다를 수 있습니다. | 설치 창이 모두 닫힌 뒤 등록 버전과 재부팅 요구를 확인합니다. 독립 VM에서 장시간 대기와 종료 후 재실행을 시험합니다. |
| P1 · 공유 | 개인정보 필터가 모든 자유 입력을 식별할 수는 없습니다. 실제 외부 앱의 붙여넣기 형식과 클립보드 정책 준수는 미확인입니다. | 공유 전 미리보기를 확인하고 승인된 시험 계정에서 전송 없이 붙여넣기만 검사합니다. |
| P2 · 환경과 배포 | 배율·해상도, WinGet 원본과 패키지 연결, 서명 없는 EXE 경고가 PC마다 다를 수 있습니다. | 배포 후보의 해시를 대조하고 클린 Windows별 화면과 복구 절차를 확인합니다. |
