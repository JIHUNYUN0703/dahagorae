# HF4 회귀 검사 결과

> 이 문서는 이전 빌드의 검증 기록입니다. 실기기 세부값은 생략했습니다. [최신 검증 결과](RESULTS.md)에서 공개 파일의 해시와 시험 범위를 확인하세요.

2026-12-24 · [감사 요약](HF4_FINAL_AUDIT.md) · [배포 판정](HF4_RELEASE_READINESS.md) · [수동 점검표](HF4_MANUAL_CHECKLIST.md)

## 기준선과 최종 집계

| 검사 시점 | Rust 통과 | UI·배포 통과 | 로컬 통과 | 로컬 실패 | 기본 명령에서 제외한 외부 연동 |
|---|---:|---:|---:|---:|---:|
| 수정 전 HF4 재실행 | 187 | 99 | 286 | 0 | 11 |
| 1차 수정 후 | 197 | 101 | 298 | 0 | 11 |
| WinGet 연결 상태의 잔여 등록까지 보완한 최종본 | 198 | 101 | **299** | **0** | 11 |

최종 Rust는 Tauri 10, Core 105, Windows 어댑터 83개다. UI·배포는 Vitest 4개 파일이다. 이전 실행, 단독 재현, 재시도, 테스트 내부 입력 조합, 문서 테스트 0개, 외부 연동과 별도 화면 실측은 299개에 더하지 않았다. 최종 외부 연동은 별도로 11개 중 10개 PASS, 0개 FAIL, 1개 NOT TESTED다.

[이전 기록](RESULTS.md)의 HF1 237개, HF2 243개, HF3 최종 260개, HF4 286개는 각 시점의 수치다. 이번에는 현재 트리에 남은 HF1~4 회귀를 실행했다. 과거 커밋을 각각 재빌드하지 않았다.

## 재현과 수정 확인

로그는 프로젝트에서 `.build/hf4-final-audit-20261224-030426/`를 기준으로 찾는다. 수정 전 실패는 결함을 확인한 근거이며 최종 검사 실패와 구분했다.

| 사례 | 수정 전 | 최종 | 근거 |
|---|---|---|---|
| 설치·등록 8.03일 때 실제 제공 8.04 | FAIL · 최신으로 표시 | PASS · 8.04 업데이트 | `red-offer.log`, `stage2-full.log` |
| 카탈로그와 맞지 않는 8.02-beta 또는 같은 ID의 잘린 두 번째 행 | FAIL · 둘 다 실행 가능 | PASS · 둘 다 확인 필요, 두 모드 실행 차단 | `red-registration2.log` |
| 설치 폴더가 명시됐으나 없는 등록 | FAIL · 등록을 신뢰 | PASS · 경로 없음을 확인 불가로 처리, 경로 원문 노출 없음 | `red-registration2.log`, `offer-fixed.log` |
| 연결된 반디집에 모의 잔여 등록 주입 | FAIL · `Current / 8.03`, 오류 경로에 버전 잔존 | PASS · `Unknown / None`, 실행 패키지 없음 | `red-stale.log`, `red-stale-controls.log`, `fixed-stale.log`, `fixed-stale-controls.log` |
| 최초 목표보다 낮은 사후 조회 | FAIL · 잘못된 완료 | PASS · 설치 미확정 또는 재부팅 보류 | `red-offer.log`, `stage2-full.log` |
| Intel 표기 변형과 다른 두 제조사 | FAIL · 3장을 4장으로 표시 | PASS · 동일 모델만 연결 | `red-hardware-controls.log`, `hardware-fixed.log` |
| GTX 1060 3·6 GiB 충돌 | FAIL · 단일·동일 모델 두 장 입력에서 경고 누락 | PASS · 실제 충돌은 하나씩 경고, 기존 정상 조합은 그대로 | `red-hardware-controls.log`, `stage2-full.log` |
| 시험 자식 종료, IPC 지연 중 연속 클릭, 6종 혼합 재시도 | 추가 대조 사례 | PASS · 중복 실행 차단, 재시도 대상·이력·재부팅 유지 | `worker-test.log`, `ui-race.log`, `stage2-full.log` |

첫 버전 비교 재현 3건과 확장 재현 4건에는 중복이 있다. 하드웨어 신규 검사 5개는 수정 전 3개 FAIL·2개 PASS였다. 최초 등록 시험의 모의 입력 형식 오류는 수정해 다시 컴파일한 뒤의 실패만 근거로 사용했다.

## 실행 명령과 결과

Windows 11 x64, Rust/Cargo 1.100.1, MSVC x64 14.51.36231, Node 26.15.0, npm 11.21.3에서 검사했다. 설치된 도구와 캐시를 사용했다.

| 명령·검사 | 결과 |
|---|---|
| `.\build.cmd preflight` | PASS · 컴파일러, Node, npm, x64 링커 |
| `.\build.cmd test` | PASS · 수정 전 `baseline.log`, 1차 `postfix-full.log`, 최종 `stage2-full.log` 모두 종료 0 |
| `cargo fmt --all --check` | PASS · 표준 test 명령에 포함 |
| `cargo test --workspace --all-targets --locked` | PASS · 198개, 외부 연동 11개 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS |
| `cargo test --workspace --doc --locked` | PASS · 실행할 문서 테스트 0개 |
| `npm.cmd --prefix ui run format:check` | PASS · Prettier |
| `npm.cmd --prefix ui test` | PASS · 101개 |
| `npm.cmd --prefix ui run build` | PASS · TypeScript `tsc --noEmit`, Vite, PNG 최적화 |
| `npm.cmd --prefix ui run notices -- --check` | PASS · 일반 구성요소 258개·고지 본문 162개, 도구 구성요소 18개·본문 224개 |
| `npm.cmd --prefix "$qa/renders/ui" run samples` | PASS · 격리 사본에서 Rust·React·Canvas 출력 확인. 라이트와 다크 내보내기 동일, PNG 261,419 / 1,164,050바이트 |
| `npm.cmd --prefix "$qa/work/ui" run release` | PASS · 격리된 Windows x64 Tauri 빌드 및 배포 검사. `baseline-release.log`, `stage2-release.log` |
| 임시 Rust UI Automation 검사 | PASS · `final-uia.log`, 검증본 프로세스 정상 종료 0 |

`$qa`는 위의 로컬 증거 폴더다. 일반 `build.cmd`의 마지막 복사 단계는 루트 파일을 덮어쓰므로 격리 사본에서 동일한 프로젝트 릴리스 스크립트를 실행했다. PowerShell의 네이티브 stderr 포맷 대신 프로세스 종료 코드, 각 테스트 결과 줄과 빌드 산출물을 대조했다.

## 설치·업데이트와 보류 상태

- 내장 카탈로그 16개의 상태, 버전, 안내 문구를 읽기 전용으로 대조했다. 설치 8.03 / 등록 8.02는 모의 입력으로 검증했다.
- 한글·영문 등록명, 버전 누락, 유사한 이름, 네트워크 오류, 미연결 및 정상 업그레이드를 구분했다. 호출 횟수는 모의 포트에서 측정했다.
- 모의 UI에서 완료·설치됨/업데이트 확인·설치 확인·조회 오류·권한 거부·실패를 각 1개로 표시했다. 뒤의 3개만 재시도하고 원래 작업 번호, `updates` 모드, 최초 6행과 재시도 3행을 유지했다. 결과는 완료 4, 확인 2, 실패 0, 재부팅 필요였다. IPC 대기 중 더블클릭은 요청 1회였다.
- 임시 상태 파일을 다시 열어 시간 초과, 늦은 종료, PID 재사용, 실행 중 수동 해제 거부, 재부팅 전후, 취소·거부·실패, 상태 파일 손상·쓰기 실패와 부분 완료를 대조했다. 시험 프로세스 종료와 디스크 기록은 실제이고 설치 등록·부팅 전환은 모의다.
- 기존 회귀에서 기본 6종·점검 5종, 일괄 대상 11종, 전문가 접힘, 검색 중 +0개, 선택 해제와 업데이트 전용 재시도, 이음오피스 별도 동의, HWMonitor Free/PRO 구분, 수동 다운로드와 고지 제목 중복 방지를 확인했다. HWiNFO와 Acrobat Reader는 기본 목록에 없었다.

## 하드웨어

| 범위 | 관측 결과 |
|---|---|
| 실기기 읽기 전용 | 사양 조회 결과와 별도 Windows 조회를 대조했다. 가상 디스플레이를 물리 GPU에 합산하지 않았다. |
| 실기기 판정 | 검수와 출고 카드의 종합 결과를 대조했다. 실기기 설정값은 생략했다. |
| 모의 GPU | GTX 1060의 양쪽 표기 생략 128조합과 순서 12조합을 각각 한 시험으로 실행했다. 내장·외장, 혼합 3사, 상표 기호, 같은 GPU 여러 장, 실제 충돌, 공유 VRAM, 불명 모델을 분리했다. 복수의 동일 카드에서 단일 모델 자동 조회를 허용하지 않았다. |
| 모의 CPU·RAM | AMD Ryzen과 Intel, 8+16 GiB·슬롯 정보 없음, 합계 불일치, 부분 조회, 속도 차이, 1~4개 모듈을 확인했다. 슬롯·채널 상태를 추정하지 않았다. |
| 모의 저장장치·WMI | SATA HDD·NVMe SSD·USB 미확인에 대응하는 앱 입력 필드를 사용했다. 물리 3개와 논리 1개를 구분하고 보조 조회 실패 시 미확인으로 남겼다. 버스 유형은 카드에 추정 기재하지 않는다. |
| 검사 화면과 출고 카드 | 부품 누락·RAM 경고·검수 7개와 종합 판정, 텍스트·PNG, 재감지 중 메모와 이전 응답 차단을 확인했다. 실제 클립보드를 사용하지 않았다. |

## 외부 연동

`cargo test --locked -p win-adapter --lib -- --ignored`에 아래 이름 필터를 두 그룹으로 지정하고 `--test-threads=1 --nocapture`로 실행했다.

| 범위 | PASS | FAIL | NOT TESTED |
|---|---:|---:|---:|
| `live_nvidia_` 4개, `live_read_only`, `live_whale_read_only`, `live_obs_and_office_read_only` | 7 | 0 | 0 |
| `live_bandisoft_signed_dry_run`, `live_ieumoffice_digest_only`, `live_portable_staging` | 3 | 0 | 0 |
| `live_bandisoft_download_only` 원본 | 0 | 0 | 1 |

실기기와 모의 GPU를 사용해 NVIDIA 공식 API와 보안 분기를 확인했다. 약관 자동 수락 옵션이 있는 원본 검사는 실행하지 않았다. 격리 사본에서 해당 옵션을 제거한 보조 검사로 반디뷰의 해시 불일치 차단과 반디집 검증을 확인했다. 이 보조 결과를 원본 검사 통과로 합산하지 않았다.

## 화면 검사

실제 EXE의 네이티브 창 제목과 접근성 제목, 탭, 프리셋, 앱 목록과 초기 설치 버튼 비활성을 확인했다. 조작 없이 정상 종료했다.

아래 표는 실제 React 화면과 모의 IPC를 사용한 Chrome 렌더링이다. 각 칸은 논리 폭×높이이며 20개 장면이 전부 통과했다. 창 장식과 작업 표시줄을 고려해 높이에서 80 논리 픽셀을 뺐다.

| 물리 해상도 가정 | 100% | 125% | 150% | 175% | 200% |
|---|---:|---:|---:|---:|---:|
| 1366×768 | 1366×688 | 1092×534 | 910×432 | 780×358 | 683×304 |
| 1920×1080 | 1920×1000 | 1536×784 | 1280×640 | 1097×537 | 960×460 |
| 2560×1440 | 2560×1360 | 2048×1072 | 1706×880 | 1462×742 | 1280×640 |
| 3840×2160 | 3840×2080 | 3072×1648 | 2560×1360 | 2194×1154 | 1920×1000 |

- 기본 11장면은 유틸리티, 기본 필수 약관, PC 점검 약관, 내역, 복구, 미연결, 검수, 출고, 로딩, 오류, 혼합 선택이다. 추가 6장면은 긴 한글·영문 부품명, 라이선스 16종, GPU 안내, 안전 마무리, 혼합 결과, 이음오피스 이중 동의다.
- 마지막 3장면은 전문가 도구를 펼쳐 OBS를 선택한 상태, 업데이트 전용 6개 선택 후 Steam 검색 중 기본 필수 +0개를 누른 상태, 마지막 앱이 시간 초과된 결과다. 전문가 업데이트 2개가 있어도 일괄 업데이트는 기본 앱 1개만 표시했다. 검색어·선택 6개와 업데이트 버튼이 유지됐으며 시간 초과를 취소 0건으로 표시하지 않았다.
- `matrix-final/metrics.json` 220건, `detail-final/metrics.json` 120건, `actions-final/metrics.json` 60건에서 논리 크기·배율, 검사 대상의 넘침·겹침, 하단 버튼, 스크롤 끝 도달과 컨트롤 접근을 점검했다. 400건 PASS, 0건 FAIL이다. 수정 전·후 같은 조합은 중복 합산하지 않았다.
- 예비 측정은 화면 전환 중 위치와 초기 렌더링 전 접근으로 실패해 표시 완료를 기다린 뒤 다시 측정했다. UI 구현은 바꾸지 않았다. 픽셀별 한글 가독성과 최소 창 높이 480 미만인 4조건은 실제 Windows에서 별도로 확인한다. [독립 시험 28개](E2E_PLAN.md)는 BLOCKED 19개, NOT TESTED 9개를 유지한다.
