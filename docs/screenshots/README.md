# 문서용 화면 재생성

저장소 루트에서 `npm --prefix ui run samples`를 실행합니다. [빌드 환경](../USAGE.md#빌드와-테스트)과 Google Chrome 또는 Microsoft Edge가 필요합니다. 새로 만든 임시 프로필에서 로컬 파일만 렌더링합니다. 현재 PC의 장치·설치 목록, 클립보드, 실제 Tauri 명령은 사용하지 않습니다.

[모의 PC](../../crates/core/tests/common/mod.rs)를 [Rust 예제](../../crates/core/examples/shipping_sample.rs)에 넣고, 실제 보고서·카드·내장 카탈로그를 [React와 Canvas](../../ui/tests/sampleView.tsx)에 제공합니다. 앱 실행 파일에는 이 예제가 들어가지 않습니다.

| 파일 | 재현 내용 |
| --- | --- |
| [utility-center.png](utility-center.png) | 라이트 테마, 조회 전 내장 카탈로그에서 기본 필수 6개를 선택한 상태 |
| [inspection.png](inspection.png) | 다크 테마, 설치 RAM 64 GiB와 모듈 합계 32 GiB 불일치 |
| [work-history.png](work-history.png) | 다크 테마, 모의 설치 결과 6개와 실패·재시도 로그, 재부팅 안내 |
| [출고 카드 PNG](../../verification/shipping-card-sample.png) · [텍스트](../../verification/shipping-card-sample.txt) · [JSON](../../verification/shipping-card-sample.json) | 검수 화면과 같은 모의 입력. Rust의 `Card::at`와 `Card::text`, UI의 `drawCard`로 생성 |

[생성 스크립트](../../ui/scripts/samples.mjs)는 라이트·다크에서 내보낸 PNG를 비교하며, 긴 모델명·복수 GPU와 저장장치·8개 모듈·여러 경고·160자 메모를 조합한 추가 PNG는 로컬 `.build`에만 둡니다. 기기와 글꼴 환경이 바뀌면 이미지 바이트가 달라질 수 있습니다. `.\build.cmd test`로 문서 데이터와 Rust 출력, UI의 카드 표시·레이아웃을 대조하세요. 이미지는 실제 설치나 물리 장치 검증의 증거로 쓰지 않습니다.

같은 스크립트에서 유틸리티 센터, 자동 검수, 작업 내역, 출고 카드 미리보기와 두 프리셋의 작업 확인창을 580×480과 960×640 CSS 픽셀로 렌더링합니다. 기본 필수 6종과 HWMonitor Free가 포함된 PC 점검 5종의 이용 조건 화면은 로컬 `.build`에서 확인합니다. 주요 컨테이너의 가로 넘침과 출고 카드 이미지 로드도 확인합니다. 이 검사는 [Windows 디스플레이 배율별 실환경 시험](../../verification/E2E_PLAN.md)과 따로 기록합니다.
