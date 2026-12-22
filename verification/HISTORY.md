# 다하고래 v0.3 개발 빌드 검증 이력

아래 수치와 해시는 각 기능을 추가하던 시점의 기록입니다. [공개 v0.3.0 검증 기록](v0.3.0.md)과 [v0.3.1 로컬 검증 기록](RESULTS.md)을 구분합니다.

## v0.3.1 신뢰성 개선 · 2026년 12월 21일

v0.3.0 태그에서 재현한 RAM 용량 불일치, GPU 미확인, 모듈 3개 구성의 누락을 수정했습니다. 출고 카드와 화면은 같은 판정을 사용합니다. 재감지 메모와 작업 이력은 현재 실행 중에만 유지합니다. [변경 내역](../docs/releases/v0.3.1.md) · [이후 독립 환경 시험](E2E_PLAN.md)

현재 화면은 [실제 UI와 모의 입력으로 생성한 이미지](../docs/screenshots/README.md)를 참고하세요. [이전 라이트 테마 화면](utilities-light.png)은 개발 이력으로 남겨 두었습니다.

## 직전 빌드의 GTX 10·16, RTX 20 및 WinGet 오류 안내 · 2026년 12월 18일

직전 EXE는 18,936,320바이트였으며 SHA-256은 `E9583D180767BBFBB171F7D9A41026819F647B64E5E0F898BE1E3C9D2931DDE7`입니다.

### 반디뷰와 반디집

반디뷰 패키지와 버전 조회는 성공했지만 WinGet이 설치를 시작하기 전에 SHA-256 불일치로 두 번 중단했습니다. 캐시를 비우고 받아도 같은 결과였습니다.

WinGet v1.30.320에서 `winget download --id Bandisoft.BandiView --exact --source winget --version 8.06 --architecture x64 --skip-dependencies`를 별도 임시 경로로 실행해 같은 오류를 재현했습니다. 표준 오류는 비어 있었고 표준 출력 마지막 줄은 `Installer hash does not match.`였습니다. [Microsoft 종료 코드 표](https://github.com/microsoft/winget-cli/blob/master/doc/windows/package-manager/winget/returnCodes.md)의 `0x8A150011`(-1978335215)과 일치합니다.

| Windows x64 배포 파일 | WinGet에 등록된 SHA-256 | 같은 공식 주소에서 직접 받은 파일의 SHA-256 |
| --- | --- | --- |
| [반디뷰 8.06](https://github.com/microsoft/winget-pkgs/blob/master/manifests/b/Bandisoft/BandiView/8.06/Bandisoft.BandiView.installer.yaml) | `617A60799311DD80886C092F556E1FD3B5FE3785B576CAA2779D01E0D4131629` | `634F32AA1C1683BFC66500AFDF44F1D9360BE0FC446BBB4C69889293240C6B25` |
| [반디집 8.02](https://github.com/microsoft/winget-pkgs/blob/master/manifests/b/Bandisoft/Bandizip/8.02/Bandisoft.Bandizip.installer.yaml) | `57DD0361B19F3A3AB15A7339CBDCBD77ACC5D5C119AFE5EC3FCD36BA4DF7F026` | `57DD0361B19F3A3AB15A7339CBDCBD77ACC5D5C119AFE5EC3FCD36BA4DF7F026` |

두 파일은 각각 8.06, 8.02이고 Windows Authenticode 서명은 모두 유효했습니다. 서명자는 `Bandisoft International Inc.`였습니다. 두 제품 모두 고정 주소를 사용합니다. 반디집은 이번 검사에서 WinGet 다운로드 종료 코드 0이었지만 배포 파일과 WinGet 등록 정보가 다른 시점에 바뀌면 같은 문제가 생길 수 있습니다.

직전 빌드는 해시 불일치 시 [반디뷰](https://kr.bandisoft.com/bandiview/) 또는 [반디집](https://kr.bandisoft.com/bandizip/) 공식 페이지를 안내했습니다. 두 페이지의 HTTP 200과 해당 제품의 다운로드 안내를 확인했습니다. 이번 빌드에서 위의 서명 검증 설치를 추가했습니다.

### NVIDIA 실조회

[공식 시리즈 메뉴](https://www.nvidia.com/Download/API/lookupValueSearch.aspx?TypeID=2)와 각 시리즈의 제품 메뉴를 [정적 매핑](../crates/core/src/drivers/nvidia.rs)과 대조했습니다. 데스크톱 48종, 노트북 32종의 시리즈명, 제품명, `psid`, `pfid`가 일치했습니다. 아래는 모의 GPU 입력으로 정적 대체 경로를 끈 상태에서 받은 실제 결과입니다. 숫자 쌍은 시리즈 ID와 제품 ID입니다.

| 제품 | Windows x64 | psid / pfid | 확인한 공식 상세 페이지 |
| --- | --- | --- | --- |
| GTX 1080 Ti | 10 | 101 / 845 | [보안 업데이트 582.78](https://www.nvidia.com/ko-kr/drivers/details/280037/) |
| GTX 1060 6GB | 11 | 101 / 817 | [보안 업데이트 582.78](https://www.nvidia.com/ko-kr/drivers/details/280037/) |
| GTX 1050 Ti 노트북 | 10 | 102 / 836 | [보안 업데이트 582.78](https://www.nvidia.com/ko-kr/drivers/details/280039/) |
| GTX 1660 SUPER | 11 | 112 / 910 | [Game Ready 621.47](https://www.nvidia.com/ko-kr/drivers/details/288987/) · [Studio 621.47](https://www.nvidia.com/ko-kr/drivers/details/288994/) |
| GTX 1660 Ti 노트북 | 11 | 115 / 899 | [Game Ready 621.47](https://www.nvidia.com/ko-kr/drivers/details/288989/) · [Studio 621.47](https://www.nvidia.com/ko-kr/drivers/details/289132/) |
| RTX 2080 Ti | 11 | 107 / 877 | [Game Ready 621.47](https://www.nvidia.com/ko-kr/drivers/details/288987/) · [Studio 621.47](https://www.nvidia.com/ko-kr/drivers/details/288994/) |
| RTX 2080 SUPER 노트북 | 11 | 111 / 919 | [Game Ready 621.47](https://www.nvidia.com/ko-kr/drivers/details/288989/) · [Studio 621.47](https://www.nvidia.com/ko-kr/drivers/details/289132/) |

상세 페이지 6개와 각 페이지의 `getDownloadDetails` 응답은 모두 HTTP 200이었습니다. 상세 ID, 데스크톱·노트북 구분, 세 시리즈의 제품 34종, Windows 10 x64(57)·11 x64(135) 지원, 다운로드 항목 존재를 확인했습니다. GTX 10의 Studio 응답은 과거 버전 581.57이어서 보안 업데이트만 표시합니다. 결과 URL과 버전은 실측 시점의 값이며 앱에서 고정하지 않습니다. 실기기의 RTX 3060과 Windows 11 조합 및 모의 RTX 30·40·50 입력도 실제 NVIDIA 응답 검사를 통과했습니다.

### 검증 범위

- **실측** · Rust 기본 테스트 121개 통과, 기본 제외 10개 중 NVIDIA 4개와 반디소프트 다운로드 검사 1개를 별도 실행해 통과했습니다. UI 테스트 51개와 rustfmt, Clippy 전체 대상 경고 금지, Prettier, TypeScript·Vite, Tauri Windows x64 배포 빌드가 통과했습니다.
- **모의** · Windows 10·11, Ti·SUPER·Notebook·Laptop GPU·Max-Q 구분, 메뉴 실패와 수동 검색, 반디뷰 실패 후 다음 앱 성공, 실패 항목만 재시도, 앱별 상태·작업 로그의 종료 코드와 원문 표시, 공식 바로가기 대상을 검사했습니다.
- **배포 파일** · 루트와 릴리스 EXE가 바이트 단위로 일치합니다. COFF 심볼과 CodeView 참조가 없고 [경로·개인정보 검사](../ui/scripts/check-release.mjs)의 전체 문자열이 ASCII 및 UTF-16LE에서 0건이었습니다. EXE에 포함된 JavaScript·CSS·글꼴·고래 배경이 빌드 출력과 일치했습니다. 별도 임시 폴더의 단독 EXE와 독립 WebView2 프로필로 `다하고래 v0.3` 창 응답 및 정상 종료(코드 0)를 확인했습니다.
- **미실행** · 앱 설치·업데이트, 드라이버 다운로드·설치, Windows 설정 변경, 클립보드 쓰기는 수행하지 않았습니다. 공식 페이지 이동은 고정 주소의 HTTP 응답과 UI 모의 호출로 검사했습니다. 실제 브라우저에서 설치까지 진행한 결과는 확인하지 않았습니다.

## 이전 배포 빌드 · 2026년 12월 18일

검증한 EXE는 18,893,824바이트이며 SHA-256은 `BDB2DF9988A4FA70C33717C5DF36B683DC2B6794C81DCD0C73CCCEF60E43D31D`입니다.

| 항목 | 확인 결과 |
| --- | --- |
| `cargo test --workspace` | 111개 통과, 실패 0개. 기본 제외된 외부 연동 검사 8개는 실행하지 않음 |
| `npm test` (ui) | 기존 45개와 배포 검사 3개 통과 |
| 정적 검사 | rustfmt, Clippy 전체 대상 경고 금지, Prettier 통과 |
| `npm --prefix ui run release` | TypeScript · Vite · Tauri v2 Windows x64 릴리스 및 배포 검사 통과 |
| PE 검사 | COFF 심볼 0개, CodeView 참조 없음, 별도 앱 PDB 없음. MSVC의 형식 13 최적화 정보만 존재 |
| 외부 단독 실행 | 임시 폴더에 EXE 1개만 복사, 별도 임시 WebView2 프로필 사용. 창 제목 `다하고래 v0.3`, 응답 정상, 창 닫기 후 종료 코드 0 |
| ZIP | 테스트용 ZIP 9,590,174바이트. 항목은 `Dahagorae.exe` 하나이며 압축 해제한 바이트와 루트 EXE가 동일 |
| ZIP SHA-256 | `0260ABF56B8AC02405DC73721A278B7B26E28F409E533E02A3F06413EDC227C0` |

ASCII 및 UTF-16LE(짝수·홀수 오프셋)에서 로컬 프로필 경로, 개발 폴더 식별자, 디버그 파일 참조 및 저장소 도메인을 [배포 스크립트](../ui/scripts/check-release.mjs)로 확인했습니다. 모든 항목이 0건이었습니다.

경로 재지정 후 Cargo 레지스트리와 rustup 경로가 없고, 사전 빌드된 표준 라이브러리의 가상 경로 접두사 298개는 같은 길이로 정규화했습니다. Tauri가 실행 위치 판별에 쓰는 파일명 `.cargo-lock`과 앱의 오픈소스 고지는 유지했습니다. 이음오피스는 기존 공식 URL과 정확히 일치하는지 테스트했습니다.

고래 아이콘 6개 크기는 원본 ICO와 동일합니다. EXE에 내장된 JS·CSS·글꼴·배경을 압축 해제해 빌드 산출물과 대조했고, 배경 PNG의 압축 해제 데이터는 원본과 동일했습니다. 구형 WebView2 프로필 재사용과 새 프로필 우선 적용을 테스트했고, 기존 백업 파일의 해시가 유지됐습니다. 실제 설치·업데이트, 설정 적용, 클립보드 쓰기는 수행하지 않았습니다.

## 이전 다하고래 빌드 검증 · 2026년 12월 18일

다음 기록은 임시 배포본을 만들기 전의 빌드(`D45B188CC9B20888100EA8CE57832AFC6C2FCCA943A7036E924E1B48EC730CA5`)를 대상으로 합니다.

### Windows 릴리스

- 단독 EXE를 임시 WebView2 데이터 폴더로 실행했습니다. Windows가 보고한 창 제목은 **다하고래 v0.3**이고, 창이 정상 응답했으며 닫은 뒤 종료 코드는 0이었습니다.
- 실행 파일의 Windows 아이콘 그룹에 저장된 16·24·32·48·64·256px 이미지가 [새 고래 ICO](../src-tauri/icons/icon.ico)의 각 크기와 바이트 단위로 일치했습니다. [원본 SVG](../assets/icon.svg)는 사이드바와 출고 카드에서도 함께 씁니다. Windows 작업표시줄의 아이콘 캐시 표시는 별도로 측정하지 않았습니다.
- 실행 파일에서 JavaScript 2개, CSS, 배경 이미지 및 글꼴을 찾아 압축을 해제하고 빌드 파일과 일치하는지 확인했습니다. 포함된 HTML의 제목과 JS·CSS 파일명도 대조했습니다.

### 유틸리티 센터

- **실측** · [공식 WinGet 매니페스트](https://github.com/microsoft/winget-pkgs/blob/master/manifests/n/NAVER/Whale/5.41.429.8/NAVER.Whale.installer.yaml)와 읽기 전용 조회에서 패키지 ID `NAVER.Whale`을 확인했습니다. 앱 어댑터에서 설치 버전 `5.41.429.7`, 제공 버전 `5.41.429.8`, 상태 **업데이트**를 반환했습니다. [웨일 공식 다운로드](https://whale.naver.com/download/) 페이지는 정상 응답했습니다.
- **혼합 검사** · WinGet 실패를 모의하고 Windows 설치 목록은 실제로 조회했습니다. 설치 버전 `5.41.429.7`을 표시하고 **확인 필요**로 남겼습니다. 이 상태에서는 설치 명령을 실행하지 않습니다.
- **모의 화면과 동작** · 빌드한 UI에 실제 기본 카탈로그와 모의 Tauri 응답을 공급했습니다. 기본 필수 6개와 PC 점검 5개를 따로 선택·해제하고 확인 단계의 패키지 ID와 대기열을 검사했습니다. 전체 선택은 11개이며 Git·이음오피스·전문가 도구는 빠집니다. 웨일 공식 사이트 열기는 체크 상태를 변경하지 않습니다.
- [기본 필수 선택 화면](../docs/screenshots/utility-center.png) · [웨일 버전 표시 화면](utilities-light.png) · 두 화면은 검증용입니다. 1200×820과 580×480에서 두 버튼의 너비가 같고 첫 여섯 항목은 3열 두 줄입니다. 기본 크기에서 버전 조회 전후 모두 접힌 전문가 도구까지 보였습니다.

### 출고 카드

- **모의 사양과 실제 렌더링** · [샘플 PNG](shipping-card-sample.png)는 빌드된 UI의 **이미지 복사 (PNG)** 요청을 클립보드에 쓰기 직전에 가로채 디코딩한 파일입니다. 미리보기와 일치하며 두 테마 모두 같은 PNG를 보냈습니다. 우측 상단 고래 마크와 다하고래 네 글자의 위치를 확인했습니다. 크기는 1380×1048이고 Windows DIB 변환도 통과했습니다.
- **문자 인코딩** · [샘플 텍스트](shipping-card-sample.txt)는 같은 모의 사양의 Rust `Card::text()` 결과입니다. **텍스트 복사** 요청과 메모 전달을 확인했습니다. 유니코드 텍스트를 UTF-16LE로 변환하고 복원한 결과 첫 줄 `【 🐋 다하고래 · PC 출고 카드 】`와 본문, 줄바꿈이 일치했습니다.
- 실제 설치·업데이트, Windows 설정 변경, 클립보드 쓰기와 다른 앱에 붙여넣기는 수행하지 않았습니다.

### 이전 빌드의 환경과 명령

사전 점검에서 `rustc --version`과 `cargo --version`은 1.100.1, `node -v`는 v26.15.0, `npm -v`는 11.21.3이었습니다. Visual Studio Community의 MSVC 14.51.36231 x64 링커를 확인했습니다.

당시 사용한 [Tauri CLI 2.13.1](https://github.com/tauri-apps/tauri/releases/tag/tauri-cli-v2.13.1) 기준입니다. 현재의 빌드 방법은 [사용 가이드](../docs/USAGE.md#빌드와-테스트)를 참조하세요.

| 명령 | 결과 |
| --- | --- |
| `cargo test --workspace` | Rust 101개 통과. 도메인 61개, Windows 어댑터 34개, Tauri 명령 6개 |
| `npm test` · `npm run build` (ui) | 프론트엔드 41개 통과, TypeScript와 Vite 프로덕션 빌드 성공 |
| `.\build.cmd test` | 전체 Rust 대상과 rustfmt, Clippy 경고 금지, Prettier, React 및 UI 빌드 통과 |
| `cargo tauri build` | Tauri v2 Windows x64 GUI 릴리스 EXE 생성 성공 |

일반 테스트는 중복을 제외하고 **142개**가 통과했습니다. 기본 실행에서 제외되는 외부 연동 검사 8개 중 `live_whale_read_only`를 별도로 실행해 통과했습니다.

## 이전 빌드의 Sea Melody UI 검증

아래 기록은 2026년 12월 17일 17시 50분(한국 시간)에 빌드한 이전 실행 파일 기준입니다.

- **빌드 확인** · EXE에 포함된 JavaScript 2개, CSS와 글꼴의 압축을 풀어 `ui/dist/assets`와 바이트 단위로 대조했습니다. 모두 일치했고 내부 HTML은 `index-Brm9vCW7.js`와 `index-D6lANo4v.css`를 참조했습니다.
- **화면 확인** · 네트워크와 실제 Windows 명령을 분리한 로컬 화면에서 모의 데이터로 네 탭을 렌더링했습니다. 기본 1200×820과 최소 580×480을 포함한 라이트·다크 화면에서 카드, 검색과 선택 도구, GPU 버튼, 동의창, 진행률, 로그의 가로 넘침을 검사했습니다. 기본 크기의 모의 목록은 버전 조회 전후 모두 너비가 926px이었고, 접힌 상태에서 목록의 세로 스크롤이 필요하지 않았습니다. 출고 카드 미리보기는 예시 사양으로 그렸습니다.
- **모의 동작** · 빌드한 UI에서 초기 선택 0개, 전문가 도구를 접은 상태의 전체 선택 11개, OBS 선택 후 접기·펼치기, 미설치·업데이트 필터, 이음오피스 동의 전 작업 시작 차단을 확인했습니다. Game Ready, Studio, 수동 검색 버튼이 모의 Tauri에 보낸 링크 번호는 각각 0, 1, 2였습니다.
- **변경 범위** · Rust 소스, 기존 테스트, IPC, 상태 관리, 주요 설정 파일 등 55개의 SHA-256이 작업 전후 동일했습니다. 출고 카드 그리기 코드와 기존 앱 심벌에서는 색상만 바꿨습니다.
- **실기기 범위** · 이 빌드에서 실시간 NVIDIA 조회와 기본 브라우저 이동은 다시 실행하지 않았습니다. 프로그램 설치·업데이트, 드라이버 파일 다운로드, Windows 설정 변경, 클립보드 쓰기는 하지 않았습니다.

## 이전 빌드의 NVIDIA 드라이버 조회 검증

다음은 UI 변경 전 같은 프로젝트에서 별도로 실행했던 외부 연동 검사입니다.

| 명령 | 이전 결과 |
| --- | --- |
| `cargo test --locked -p win-adapter --lib live_nvidia_driver_pages_only -- --ignored --nocapture` | 실기기 GPU·OS 감지 및 공식 Game Ready·Studio 결과 2건 확인 |
| `cargo test --locked -p win-adapter --lib live_nvidia_series_samples -- --ignored --nocapture` | 대표 모델 10개에 대해 모의 입력과 실제 NVIDIA 응답으로 각 2건 확인 |

버전과 상세 주소는 2026년 12월 17일의 조회 결과입니다. 앱은 조회할 때마다 공식 서비스에서 드라이버 정보를 새로 받습니다.

### 이전 EXE와 기본 브라우저에서 직접 확인한 결과

이전 실행 파일(SHA-256 `143D9569F46CBF89C0135487A882BD4FD0D7F09285FFF911A95BDA8D734E220A`)를 실행했습니다. Windows 접근성 API를 통해 GPU 및 공식 페이지 버튼을 확인했습니다. 각 페이지 버튼에 표시된 주소를 Chrome에서 실제로 열린 주소 및 제목과 대조했습니다.

| 누른 버튼 | 확인 결과 | 버튼 호출부터 확인까지 |
| --- | --- | --- |
| GPU 드라이버 | NVIDIA GeForce RTX 3060, GeForce RTX 30 Series, Windows 11 x64. 두 드라이버 버전 모두 621.47 | 약 0.71초 |
| Game Ready 공식 페이지 열기 | [상세 페이지 288987](https://www.nvidia.com/ko-kr/drivers/details/288987/) · Chrome 제목에 GeForce Game Ready 드라이버 621.47 및 Windows 11 표시 | 약 1.24초 |
| Studio 공식 페이지 열기 | [상세 페이지 288994](https://www.nvidia.com/ko-kr/drivers/details/288994/) · Chrome 제목에 NVIDIA Studio 드라이버 621.47 및 Windows 11 표시 | 약 1.62초 |

위 시간은 접근성 API로 결과를 읽는 데 걸린 시간을 포함한 단일 실행 측정값입니다. 두 버튼 모두 수동 검색 화면을 거치지 않고 각 드라이버의 공식 상세 페이지를 열었습니다. 별도 비공개 브라우저에서도 두 페이지의 지원 제품 데이터에 데스크톱 GeForce RTX 3060이 있고 Windows 11과 각기 다른 데스크톱용 다운로드 링크가 표시되는 것을 확인했습니다. 이 별도 브라우저에서 Game Ready의 ‘지원되는 제품’ 탭 본문은 빈 영역으로 보여 제품명은 페이지 데이터에서 확인했습니다.

### 실기기 조회와 공식 정보 대조

- Windows 11 x64에서 DXGI와 WMI 모두 데스크톱 NVIDIA GeForce RTX 3060을 보고했습니다. [Rust 조회기](../crates/win-adapter/src/nvidia.rs)는 `psid=120`, `pfid=942`, `osID=135`로 두 종류를 병렬 요청했습니다. 로컬 감지를 포함한 두 번의 조회는 약 0.35초와 1.72초가 걸렸습니다.
- [Game Ready 621.47](https://www.nvidia.com/ko-kr/drivers/details/288987/)과 [Studio 621.47](https://www.nvidia.com/ko-kr/drivers/details/288994/)은 버전이 같아도 페이지가 다릅니다. 검색 기록·쿠키를 전달하지 않고 각 웹페이지와 페이지의 `getDownloadDetails` 데이터를 새로 요청했습니다. 상세 ID, 종류, 버전, 데스크톱 RTX 3060 지원, Windows 11 지원, 다운로드 항목 존재를 확인했습니다. 설치 파일에는 접속하지 않았습니다.
- [NVIDIA 공식 수동 검색](https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm)의 `getMenuArrayProductOperatingSystemMetaData`와 [코드 매핑](../crates/core/src/drivers/nvidia.rs)을 대조했습니다. 제품명·시리즈명·제품군 ID·제품 ID·OS ID의 136개 조합이 일치했습니다. 데스크톱 41종, 노트북 27종에 Windows 10 x64(57)와 Windows 11 x64(135)를 각각 적용한 값입니다.
- [Windows 10](https://learn.microsoft.com/en-us/windows/release-health/release-information)과 [Windows 11](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information)의 빌드, OS 제품명·버전, 클라이언트 여부, x64 환경을 대조합니다. 이름이 같은 구형 SKU는 [PCSystemType](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-computersystem)도 확인합니다.

### 모의 GPU와 실제 공식 응답

각 시리즈의 데스크톱·노트북 조건 10개를 구성했습니다. 실제 NVIDIA 응답은 10개 모두 Game Ready와 Studio가 검증됐습니다. 아래 PC를 물리적으로 검사한 것은 아닙니다.

| 시리즈 | 데스크톱 모델과 Windows · psid/pfid | 노트북 모델과 Windows · psid/pfid |
| --- | --- | --- |
| GTX 16 | 1630 · 10 · 112/993 | 1660 Ti · 11 · 115/899 |
| RTX 20 | 2060 SUPER · 11 · 107/902 | 2070 SUPER · 10 · 111/920 |
| RTX 30 | 3060 Ti · 10 · 120/934 | 3060 Laptop GPU · 10 · 123/940 |
| RTX 40 | 4070 Ti SUPER · 11 · 127/1040 | 4080 Laptop GPU · 11 · 129/1005 |
| RTX 50 | 5070 Ti · 11 · 131/1068 | 5090 Laptop GPU · 10 · 133/1073 |

### 모의 동작과 미검증 범위

- [분류 테스트](../crates/core/tests/drivers.rs)와 [응답 테스트](../crates/core/tests/nvidia.rs)에서 미매핑·비NVIDIA·미확인 OS, 복수·가상 GPU, 제품·종류·OS 불일치, 비정상 URL, 베타와 비활성 패키지를 구분했습니다. 미확인 모델·OS와 비NVIDIA는 API를 요청하지 않습니다.
- 응답이 없는 작업을 주입해 두 요청이 하나의 제한 시간을 공유하는지 확인했습니다. 테스트에서는 25ms, 실제 앱에서는 5초입니다. 한쪽 결과 누락, 시간 초과 또는 검증 실패 시 이전 결과를 제거합니다. 확인된 GPU가 하나일 때만 즉시 NVIDIA 수동 페이지를 여는 요청을 보냅니다. 복수 GPU는 직접 선택합니다.
- [화면 테스트](../ui/tests/workflows.test.tsx)는 두 탭, 동일 버전의 서로 다른 링크, 시간 초과, 브라우저 열기 실패, 수동 재시도, 탭 이동과 창 닫기 뒤의 늦은 응답을 확인했습니다. [Tauri 명령 테스트](../src-tauri/src/commands.rs)는 이전 조회 번호 및 유효하지 않은 GPU·링크 번호를 거부했습니다.
- 이전 실행 파일에 포함된 자바스크립트와 CSS를 추출해 메모리에서 압축을 풀고 빌드 출력과 바이트 단위로 대조했습니다. 일치한 `index-S5saFBYM.js`에 실기기 Rust 응답을 넣어 jsdom에서 실행했습니다. WebView의 직접 네트워크 요청은 0회였습니다. Game Ready·Studio·수동 검색은 각각 링크 번호 0·1·2를 요청했고, 재조회 시간 초과 시 새 조회의 수동 링크 0번만 요청했습니다. Tauri 호출과 브라우저 실행은 모의 처리했습니다.
- 위 실제 EXE 검사에서는 다운로드나 수동 검색 버튼을 누르지 않았습니다. 프로그램 설치·업데이트, 드라이버 파일 다운로드, Windows 설정과 클립보드 쓰기는 수행하지 않았습니다. 실제 설치 후 동작은 검사 범위에 포함하지 않았습니다.

### 이전 빌드의 안전 마무리와 유틸리티

- [설정 목록](../crates/core/src/settings.rs)과 [모의 쓰기·복원 테스트](../crates/core/tests/finish.rs)에서 게임 모드, HAGS, 마우스 가속을 적용하거나 복원하지 않는지 확인했습니다. 실제 PC에서는 미리보기까지만 진행했습니다.
- 당시 카탈로그에서 OBS와 이음오피스가 전체 선택에 포함되지 않았습니다. 현재 기본 카탈로그와 선택 규칙은 [사용 가이드](../docs/USAGE.md#유틸리티-센터)에 정리했습니다.
- [이음오피스 공식 릴리스](https://github.com/pblsketch/ieumoffice/releases/tag/v0.14.2)의 [공개 메타데이터](https://api.github.com/repos/pblsketch/ieumoffice/releases/tags/v0.14.2)와 [코드](../crates/win-adapter/src/office.rs)의 다운로드 주소, 파일명 `IeumOffice-Setup-0.14.2.exe`, 크기 292,485,126바이트와 SHA-256 `F5A19210D58F76B46543219B8F9FDC2943957B79ECD4998A829A297FD6E5A487`이 일치합니다. 설치 파일은 받지 않았습니다.
- 이음오피스는 Windows 설치 목록을 정상적으로 끝까지 읽어 등록이 없으면 **미설치**입니다. 제품명과 0.14.2 이상 버전이 확인되면 **설치됨**, 이전 버전이면 **업데이트**, 조회 실패나 버전 미확인은 **확인 필요**입니다. 설치 프로그램 종료 코드가 0 또는 3010이더라도 재조회에서 설치가 확인되지 않으면 성공으로 처리하지 않습니다.
