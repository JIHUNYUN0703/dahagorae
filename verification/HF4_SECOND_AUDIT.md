# 다하고래 v0.3.1 HF4 2차 감사

> 이 문서는 수정 전 후보의 검증 기록입니다. 이후 [설치 보류 해제 문제를 수정](HF4_RC01_FIX.md)했습니다. [정식판 검증 결과](RESULTS.md)에서 현재 파일과 남은 실환경 시험을 확인하세요.

2026-12-24 · Windows x64 · [1차 감사](HF4_FINAL_AUDIT.md) · [이전 회귀 결과](HF4_REGRESSION_RESULTS.md) · [독립 환경 점검표](HF4_MANUAL_CHECKLIST.md)

**네 결함을 모두 수정 전 재현하고 수정 후 같은 입력으로 확인했다.** 기존 299개와 새 회귀 9개가 통과했다. 실제 설치는 실행하지 않았다. 버전은 `v0.3.1 HF4`, 내부 버전은 `0.3.1`로 유지했다.

## 작업 기준

- `main`의 `c52c6d28cd14dc4e1e99ea158f54c8668260e3a6` 위 로컬 작업 트리에서 시작했다. 추적 파일 변경 62개와 미추적 36개, 스테이징 0개였다.
- 로컬 검증 폴더는 `.build/hf4-second-audit-20261224-070748/`이다. 이 문서의 로그와 사본 경로는 이 폴더를 기준으로 한다. 프로젝트에 남은 기존 HF4와 새 후보는 표시 버전이 같아 해시로 구별한다.
- `before/source/`에 시작 시점의 소스·문서·자산 158개를 복사했다. `before/manifest.json`에 이 파일들과 기존 EXE 7개, 사용자 백업 2개의 해시를 기록했다. 루트 EXE와 1차 최종 후보는 `before/root/`와 `before/verified/`에도 복사했다. `red-source/`는 제품 판정을 바꾸기 전 테스트 추가분이다.

## 결함별 재현과 판정

| 결함 | 원인·입력 | 수정 전 | 수정 후 |
|---|---|---|---|
| P0-1 · 설치 직후 폴더 검증 | 설치 8.02 → 목표 8.03, 종료 코드 0, WinGet 8.03, 명시된 설치 폴더 없음. 설치 직후에는 `inspect_package`에서 바로 `after_exit`로 넘어갔다. | 일반 조회 `Unknown`, 직후 `Verified`, 보류 해제 | 같은 ID로 등록 경로까지 확인한다. 일반 조회 `Unknown`, 직후 `Unconfirmed`, 보류 유지와 재요청 차단 |
| P1-1 · 최초 목표 미달 | 8.02 → 8.03 작업에서 사후 설치·등록 버전 모두 8.02. `0x8A15002B`와 `0x8A15010D`가 반환하는 `AlreadyCurrent`가 최초 목표 검사에서 제외됐다. | 두 코드 모두 이미 최신으로 건너뛰고 보류 해제 | 두 코드 모두 `Unconfirmed`, 최초 목표 8.03 기록과 보류 유지 |
| P1-2 · 비정상 버전 | 최신 8.04, `Bandizip Bandisoft.Bandizip 8..03 8.04 winget`. 문자 종류 검사만 통과하면 비교 불가능한 숫자열도 이름이 포함된 버전처럼 취급됐다. | `Update`, 설치 허용·업데이트 전용 모두 `Run(Upgrade)` | `Unknown`, 두 모드 모두 실행 대상에서 제외. 잘못된 최신 버전은 조회 단계에서도 거부 |
| P2-1 · GTX 1060 | DXGI 이름 3GB·전용 6 GiB 또는 이름 6GB·전용 3 GiB, WMI 이름 `GTX 1060`. WMI 용량이 있을 때만 비교했다. | 두 방향 모두 경고 0건. WMI 조회 실패 때도 누락 | 두 방향 각각 `GpuMemoryLabelMismatch` 1건, 종합 경고와 출고 카드 근거 일치 |

### 설치 후 조회와 보류 파일 검증 방법

`winget/install_tests.rs`에서 WinGet 응답·외부 프로세스 결과·Windows 등록 값만 모의로 제공했다. 앱의 `inspect`, `decide`, `Recovery::protect`, `Winget::install`, `after_exit`와 보류 파일 처리를 그대로 실행했다. 설치 명령이 외부에서 실행되지 않도록 임시 폴더의 존재하지 않는 EXE를 지정하고 생성된 명령의 ID·동작·소스 지정 옵션을 검사했다.

1. 일반 조회에서 `show → list → 등록 확인`을 거친 후 업그레이드 판단을 확인했다.
2. WinGet 소스를 확인하고 모의 업그레이드 직전에 임시 `pending.json`의 설치 전 8.02와 목표 8.03을 읽었다.
3. 수정 전 사후 호출은 `show → list`에서 끝났다. 수정 후에는 `show → list → 등록 확인` 순서였다. 별도 사용자 카탈로그의 `Google.Chrome.EXE` 대조군은 설치 후 원래 선택한 대체 ID만 조회했다. 기본 목록은 변경하지 않았다.
4. 결과 직후의 파일을 읽고 일반 조회를 별도로 실행했다. 같은 경로를 새 복구 인스턴스로 다시 열어 보류 개수·내용이 동일하며, 보류 중 같은 앱을 다시 시작할 수 없는지 검사했다.

### 정상 대조군과 경계 조건

| 조건 | 검증 결과 |
|---|---|
| 8.01, 8.02, 8.02.1로 사후 카탈로그와 설치 버전이 함께 변경 | 최초 목표 미달. 종료 0과 두 예외 코드 모두 완료 미확정, 보류 유지 |
| 8.03, 8.03.0, 8.04로 사후 카탈로그와 설치 버전이 함께 변경 | 목표·동등·상위 충족. 종료 0은 `Verified`, 두 예외 코드는 `AlreadyCurrent`로 유지하고 보류 해제 |
| 명시된 설치 폴더가 없는 경우, 두 예외 코드 또는 3010 | 두 예외는 미확정, 3010은 재부팅 후 확인 필요. 세 경우 모두 보류 |
| `8..03`, `.8.03`, `8.03.`, `8...03`, `8.+3`, `8.-3` | 설치 열·제공 열에 각각 적용해 자동 실행 차단. `show`의 첫 버전이 잘못됐을 때 다음 구버전으로 넘어가지 않음 |
| 일반 숫자·날짜·영문·빌드 버전 | `8.04`, `2026.12.24`, `2.51.0.windows.1`, `v2.0.0-rc.1`, `8.03+1`, `2026b`, `1.0_x64`의 동일 버전 확인 및 명시된 유효 업데이트 허용 |
| 전용 VRAM과 이름 | 정확한 외장 3·6 GiB만 사용했다. 용량 미표기·WMI 실패에서도 DXGI 자체 충돌을 표시한다. 두 이름이 서로 다른 경우 기존 경고를 우선해 한 GPU에서 한 건만 표시한다. |
| 잘못된 경고 방지 | 기존 128개 용량 생략 조합과 12개 순서 조합 통과. 일치하는 값, 6 GiB보다 1바이트 작은 값, 내장·다른 제조사·다른 모델·내외장 미확정 대조군에서 새 충돌 경고 0건 |

신규 회귀 검사 한 번에 업그레이드 요청 23건을 모의 실행했다. 개별 입력 수와 GPU 조합 수는 테스트 개수에 더하지 않았다. 데이터의 비교와 판정은 Rust에서 확인했다. GPU의 실제 장착 시험·실제 외부 설치 성공을 뜻하지 않는다.

## 회귀와 빌드 결과

| 범위 | PASS | FAIL | 미실행 | 비고 |
|---|---:|---:|---:|---|
| 수정 전 기존 로컬 검사 | 299 | 0 | 0 | Rust 198, UI·배포 101 |
| 제품 수정 전 신규 검사 | 4 | 5 | 0 | 4개 결함 재현. 폴더 누락을 정상 종료와 예외 종료로 분리 |
| 수정 후 기존 검사 | 299 | 0 | 0 | 기존 Rust 테스트 이름 전부 대조, UI 파일 45개 해시 동일 |
| 수정 후 신규 검사 | 9 | 0 | 0 | WinGet·복구 경로 5, 버전 구문 2, 하드웨어 2 |
| **최종 로컬 합계** | **308** | **0** | **0** | **Rust 207 + UI·배포 101** |
| 기존 외부 연동 | 0 | 0 | 11 | 이번 감사에서 NOT TESTED. 1차 결과를 가져와 합산하지 않음 |

수정 전후 검사와 반복 실행은 별도로 기록했다. 최초 대체 ID 모의 검사에서는 별도 일반 재조회까지 선택 ID로 고정해 시험 자체가 실패했다. 이 두 호출의 경계를 분리한 뒤, 제품 수정 전에 대체 ID 대조군이 통과하는지 먼저 확인했다. `red-all.log`가 비교 기준이다. `green-all.log`는 동일 검사의 수정 후 결과이고 `green-journal.log`는 파일 보존·정확한 명령 인자 검사를 더한 결과다.

| 명령 | 결과와 근거 |
|---|---|
| `.\build.cmd preflight` | PASS · x64 MSVC 14.51.36231, Rust/Cargo 1.100.1, Node 26.15.0, npm 11.21.3 |
| `.\build.cmd test` | PASS · `baseline.log`와 `full.log` 모두 종료 0 |
| `cargo test --locked -p win-adapter -p dahagorae-core --lib --test assessment --no-fail-fast second_audit -- --nocapture --test-threads=1` | 수정 전 FAIL(종료 101) → 수정 후 PASS(종료 0) |
| `cargo fmt --all --check` | PASS |
| `cargo test --workspace --all-targets --locked` | PASS · 207개, 별도 11개 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS |
| `cargo test --locked -p win-adapter --lib -- second_audit installer_slot_is_exclusive --test-threads=8` | PASS · 설치 잠금 포함 8개 검사를 병렬 실행, 중복 집계 제외 |
| `cargo test --workspace --doc --locked` | 종료 0 · 문서 테스트 0개 |
| `npm.cmd --prefix ui run format:check`, `npm.cmd --prefix ui test` | PASS · Prettier, Vitest 4개 파일 101개 |
| `npm.cmd --prefix ui run build` | PASS · TypeScript `tsc --noEmit`, Vite, PNG 최적화 |
| `npm.cmd --prefix ui run notices -- --check` | PASS · 일반 고지 258개 구성요소·162개 본문, 도구 고지 18개 구성요소·224개 본문 |
| `npm.cmd --prefix "$qa/work/ui" run release` | PASS · 격리 사본의 프로젝트 표준 Tauri 릴리스 스크립트, `release.log` |
| `git diff --check` | PASS · 스테이징 변경 없음 |

`$qa`는 위의 로컬 검증 폴더다. 원본을 교체하는 기본 복사 단계는 실행하지 않았다. 기존 로컬 의존성을 복사한 별도 작업 사본에서 Windows x64 릴리스를 만들었다.

## 변경 파일

| 파일 | 변경 이유 |
|---|---|
| [winget.rs](../crates/win-adapter/src/winget.rs) | 사후 조회와 등록 확인 통합, 선택 ID 고정, 버전의 점 구분 필드 검증과 테스트 전용 모의 입출력 |
| [recovery.rs](../crates/win-adapter/src/recovery.rs) | 두 완료 유형에 동일한 목표 검증 적용, 확정 처리의 호출 범위 축소, 테스트 전용 임시 복구 저장소 연결 |
| [hardware.rs](../crates/core/src/hardware.rs) | WMI 용량이 빠져도 DXGI 이름과 정확한 측정값 비교 |
| [utilities.rs](../crates/win-adapter/src/utilities.rs) | 실제 프로세스 단위 설치 잠금을 쓰는 테스트끼리의 간섭만 방지 |
| [install_tests.rs](../crates/win-adapter/src/winget/install_tests.rs) | 신규. 실제 호출 순서, 대체 ID, 종료 코드, 보류 파일과 재요청 회귀 |
| [registration_tests.rs](../crates/win-adapter/src/winget/registration_tests.rs) | 잘못된 버전과 정상 버전의 대조 검사 |
| [assessment.rs](../crates/core/tests/assessment.rs) | VRAM 양방향 충돌, 중복 경고, 불확실한 입력, 출고 카드 회귀 |
| `verification/HF4_SECOND_AUDIT.md` | 신규. 이번 감사의 증거와 배포 파일 식별 |

기존 테스트의 판정 기준을 유지했다. 테스트용 입출력과 직렬화 잠금은 `cfg(test)`로 격리했다. UI·프로그램 구성·버전·의존성·사용자 설정은 변경하지 않았다.

## Windows x64 산출물과 원본 보존

| 구분 | 경로 (프로젝트 기준) | 크기(바이트) | SHA-256 |
|---|---|---:|---|
| **이번 검증용 후보** | `.build/hf4-second-audit-20261224-070748/verified/Dahagorae.exe` | 19,412,992 | `C04F790E6621DBFFE81EB702DEE988E428404B579AA28AE09619190E2F0105E3` |
| 이전 검증본 보존 | `.build/hf4-final-audit-20261224-030426/verified/Dahagorae.exe` | 19,408,384 | `84EE2842C2CC721942E8BC1960D5D3A2D8DCC8D16C04F0B07BA6BF12D2B5BEF1` |
| 기존 루트·기존 릴리스 보존 | `Dahagorae.exe`, `target/release/Dahagorae.exe` | 19,402,240 | `B6BB250FC5A52F80112863958E354C72DDCE88717A03497CEFC0389B49EB1CC0` |

- 후보는 격리 빌드 출력 `work/target/release/Dahagorae.exe`와 전체 바이트가 같다. 이전 검증본보다 4,608바이트 크다. `verified/`에는 후보 한 파일만 둔다.
- PE32+ AMD64 형식, 파일·제품 버전 `0.3.1`, 내장 HTML의 제목 ‘다하고래 v0.3.1 HF4’를 확인했다. EXE에서 압축을 해제한 JS 3개·CSS·폰트·배경 6개는 빌드 출력과 일치했다. HTML은 제목과 진입 스크립트·스타일 참조를 대조했다.
- 기존 배포 검사 기준 16개 문자열은 ASCII·UTF-16LE 검색 0건이다. COFF 심볼과 RSDS 표식이 없고, 후보의 Authenticode 상태는 `NotSigned`다. 관련 기록은 `build-inputs.json`, `verify.cjs`, `artifact.json`에 남겼다.
- 기존 7개 EXE와 사용자 백업 2개의 SHA-256은 시작 시점과 일치했다. 루트와 1차 검증본은 각각 작업 전 복사본과 바이트도 대조했다. Git 커밋·푸시·태그·Release 게시와 루트 교체는 하지 않았다.

## 미검증과 판단

**네 결함의 로컬 회귀와 후보 빌드 PASS. 판정은 [기존 CONDITIONAL GO](HF4_RELEASE_READINESS.md)를 유지한다. 독립 Windows 시험에 사용할 수 있으며 일반 공개는 보류한다.** 이번 후보의 실제 창 실행, 실제 설치·업데이트·제거, Windows 설정 변경, OS 재부팅과 실물 GTX 1060 장착 시험은 진행하지 않았다. [독립 환경 시험](E2E_PLAN.md) 28개의 기존 상태는 BLOCKED 19개, NOT TESTED 9개로 유지한다.

독립 시험에서는 설치 직후 등록이 늦게 반영되거나 설치 폴더가 사라진 상태, 목표 버전보다 낮은 두 종료 코드의 재실행 차단, 정상 등록 복원 후 보류 해제, 실물 3GB·6GB 카드의 WMI 용량 미표기 사례를 우선 대조한다. 이때 명시된 폴더가 없거나 확인 불가능한 경우와 선택 필드인 `InstallLocation` 자체가 없는 경우를 구분한다. 후자는 기존 정책대로 경로 정보 누락만으로 실패시키지 않는다.
