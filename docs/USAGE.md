# 다하고래 v0.3.1 HF4 사용 가이드

[프로젝트 소개](../README.md) · [변경 내역](releases/v0.3.1.md) · [검증 기록](../verification/RESULTS.md) · [빌드와 테스트](#빌드와-테스트)

이 가이드는 [다하고래 v0.3.1](https://github.com/JIHUNYUN0703/dahagorae/releases/tag/v0.3.1) 기준입니다. 앱에는 **v0.3.1 HF4**로 표시됩니다. [v0.3.1 체크섬](https://github.com/JIHUNYUN0703/dahagorae/releases/download/v0.3.1/Dahagorae.exe.sha256)과 [이전 버전 v0.3.0 체크섬](releases/Dahagorae.exe.sha256)을 구분하세요. [v0.3.0](https://github.com/JIHUNYUN0703/dahagorae/releases/tag/v0.3.0)에서는 다시 감지하면 메모가 사라지며 부품별 경고가 카드 요약에서 빠질 수 있습니다.

Windows 10·11 x64에서 `Dahagorae.exe`를 일반 권한으로 실행하세요. [Microsoft Edge WebView2 런타임](https://developer.microsoft.com/microsoft-edge/webview2/)이 필요하며, WinGet을 사용하려면 Microsoft [앱 설치 관리자](https://learn.microsoft.com/windows/package-manager/winget/)가 있어야 합니다. 실행 파일에는 배포자 코드 서명이 없습니다.

첫 화면은 유틸리티 센터입니다. 왼쪽 아래에서 시스템·라이트·다크 테마를 선택합니다. 앱을 열면 사양 감지나 버전 조회를 자동으로 시작하지 않습니다. 사양 감지, 검수, 설정 비교와 출고 카드 작성은 로컬에서 처리합니다. 외부 배포처의 버전이나 설치 파일을 받으려면 인터넷 연결이 필요합니다.

## 유틸리티 센터

기본 카탈로그에는 앱 15개가 있습니다. 처음에는 모두 미선택이며 전문가 도구는 접혀 있습니다.

| 선택 방법 | 앱 |
| --- | --- |
| 기본 필수 · 5개 | 반디집, 카카오톡, 네이버 웨일, Discord, Steam |
| PC 점검 · 5개 | CPU-Z, GPU-Z, HWMonitor Free, CrystalDiskInfo, CrystalDiskMark |
| 개별 선택 | Git, 이음오피스 |
| 전문가 도구 · 개별 선택 | Process Explorer, Autoruns, OBS Studio |

**HWMonitor Free**는 WinGet `CPUID.HWMonitor`를 사용합니다. 유료판 HWMonitor PRO와 구별하며, 기존 HWiNFO를 삭제하거나 유료판을 교체하지 않습니다. Git은 필요한 경우에만 선택하세요. 다하고래 자체를 실행하는 데 필요하지 않습니다.

### 이용 조건 확인

왼쪽 위 로고를 눌러 **외부 프로그램 이용 조건**을 펼치면 내장 15종의 안내를 볼 수 있습니다. 작업 확인창에는 선택한 앱의 주의 사항과 공식 링크가 표시됩니다. 링크를 누르면 기본 브라우저가 열립니다. 링크를 여는 것만으로 작업이 시작되거나 동의가 처리되지 않습니다.

업무용 사용, 고객 PC 설치·인도와 설치 파일 재배포에는 서로 다른 조건이 적용될 수 있습니다. 예를 들어 [Steam](https://store.steampowered.com/subscriber_agreement/?l=koreana)은 원칙적으로 개인·비상업적 사용을 전제로 합니다. [제품별 사용 조건](THIRD_PARTY.md)을 확인하고 권한이 없는 앱은 선택에서 빼세요. 사용자 추가 앱은 직접 등록한 배포처에서 약관을 확인하세요.

기존 확인 절차에 따라 선택한 앱과 WinGet 원본 조건에 동의한 후에만 진행합니다. WinGet은 이 동의를 바탕으로 무인 실행에 필요한 약관 옵션을 사용합니다. 이음오피스는 별도 동의가 필요합니다. 설치 중 표시되는 승인 요청과 실행 시점의 서비스 약관도 직접 확인하세요.

### 앱 선택과 실행

1. **기본 필수**와 **PC 점검** 중 원하는 묶음을 누릅니다. 기본 필수 앱은 3열 목록의 첫 두 줄에 배치됩니다. 두 묶음을 함께 선택할 수 있고, 묶음을 해제해도 그전에 직접 선택한 앱은 남습니다.
2. **전체 버전 확인**을 누르면 설치 상태를 조회합니다. **전체**와 **미설치 · 업데이트만**을 전환하거나 이름, 분류, 상세 상태로 좁힐 수 있습니다. 조회하지 않은 앱이나 판정이 불확실한 앱은 미설치로 간주하지 않습니다.
3. **기본·점검 앱 선택 (+N)**은 지금 보이는 프리셋 앱 중 추가 가능한 N개를 더합니다. Git, 이음오피스, 전문가 도구와 사용자 추가 앱은 직접 체크합니다. 전문가 도구를 접어도 체크와 선택 개수는 유지됩니다. **선택 해제**는 숨겨진 선택도 지웁니다.
4. 아래에서 원하는 작업을 고르고 확인창의 대상·배포처를 확인합니다. 사용 조건에 동의하고 **작업 시작**을 누릅니다. 하단 선택 개수를 누르면 선택한 앱만 모아 볼 수 있습니다.

| 작업 | 실제 범위 |
| --- | --- |
| 표시된 업데이트 선택 (N) | 현재 선택을 화면에 보이는 업데이트 N개로 교체합니다. 개별 앱은 이미 직접 체크한 경우에만 포함합니다. 이 버튼 자체는 설치를 시작하지 않습니다. |
| 일괄 업데이트 N개 | 전체 카탈로그에서 두 프리셋 10개 중 업데이트가 확인된 앱만 모읍니다. 검색어나 필터, 전문가 도구를 펼친 상태, 직접 체크한 개별 앱은 포함 여부에 영향을 주지 않습니다. |
| 선택 설치·업데이트 / 선택 업데이트 | 현재 체크된 앱의 작업을 확인합니다. 업데이트 전용 작업은 실행 직전에 미설치로 바뀐 앱을 건너뜁니다. |

예를 들어 반디집, OBS Studio, 이음오피스의 업데이트가 있으면 업데이트 가능 3개, 일괄 업데이트 1개, 개별 확인 2개입니다. 설치 보류 중인 앱은 일괄 작업에서 제외합니다.

Windows에 정확히 등록된 내장 앱을 WinGet 설치 목록에서 연결하지 못하면 **설치됨 · 업데이트 확인 필요**로 표시합니다. 버전 정보가 빠지면 **버전 미확인**을 함께 표시합니다. 앱 자체 업데이트를 확인하거나 **전체 버전 확인**을 다시 실행하세요. 예를 들어 기본 필수 5개 중 카카오톡만 이 상태이고 나머지 4개가 설치되면 완료 4개, 실패 0개, 업데이트 확인 필요 1개입니다. 카카오톡 설치와 일반 실패 재시도는 생략합니다.

### 진행 상황과 재시도

- 반디집 8.03이 설치된 PC에서 WinGet이 8.02까지만 제공하는 경우처럼 설치 버전이 더 높고 적용할 업데이트가 없으면 **이미 설치됨**으로 표시합니다. 설치 프로그램을 실행하지 않으며 실패나 재시도 대상에 포함하지 않습니다.
- 하단 **진행 상황** 또는 **작업 내역**에서 **앱별 상태**와 시간순 **작업 로그**를 확인합니다. 로그에는 최초 실행과 재시도의 구분, WinGet 종료 코드, 한국어 안내와 표준 출력·표준 오류의 마지막 유효 줄이 남습니다. 민감한 정보가 없는지 확인한 뒤 공유하세요.
- 설치 실패, 권한 거부, 조회 오류를 따로 집계하고 다음 앱을 진행합니다. 최근 작업에서 이 상태인 앱은 보류나 재부팅 제한이 없을 때 다시 시도할 수 있습니다. **선택 항목 재시도** 또는 작업 내역에서 대상을 다시 확인하세요. 성공한 항목을 다시 실행하거나 완료 건수를 더하지 않습니다. 설치 여부 자체가 불분명하면 **확인 필요**로 표시하며 자동 설치하지 않습니다.
- 예를 들어 기본 필수 5개 중 4개 성공, 1개 실패 후 재시도에 성공하면 5/5개 처리, 완료 5, 실패 0, 재시도 1회입니다. 먼저 성공한 앱이 재부팅을 요구했다면 그 안내도 남습니다. [모의 작업 로그 화면](screenshots/work-history.png)
- **남은 작업 취소**는 이미 실행 중인 설치를 강제 종료하지 않습니다. 30분이 지나도 설치가 끝나지 않으면 완료 여부를 미확정으로 두고 뒤의 앱을 중단합니다. 설치 창을 확인하고 종료 후 **전체 버전 확인**을 실행하세요. 이전 설치를 기다리는 동안 새 설치를 차단합니다. 설치 상태가 불분명한 앱은 재조회로 확인될 때까지 보류합니다. 재부팅이 필요한 경우 Windows를 다시 시작한 뒤 버전을 재확인하세요.
- 독립된 작업을 시작해도 이전 결과는 작업 내역의 선택 목록에 남습니다. 앱을 닫으면 상세 로그와 재시도 기록은 사라집니다. 미완료 설치와 재부팅 기록은 다음 실행까지 보존합니다.

### 설치 보류와 복구

1. 앱을 다시 열면 이전 설치의 종료 여부와 현재 등록 버전을 확인합니다. 대기열을 복원해 실행하거나 외부 프로그램을 자동으로 열지 않습니다. 설치 진행 중에는 새 설치를 기다려 주세요.
2. 설치 창이 닫힌 뒤 **설치 상태 다시 확인**을 누르세요. 재부팅 필요 안내가 있으면 작업을 저장하고 Windows를 다시 시작한 뒤 확인합니다. 다하고래만 다시 여는 것으로는 재부팅이 확인되지 않습니다. 사용자 추가 앱은 **전체 버전 확인**으로 정확한 패키지 버전을 확인하세요.
3. **설치 종료 결과 미확인**은 설치 프로그램의 종료 기록이 없어 재부팅 필요 여부를 알 수 없다는 뜻입니다. 설치 창이 사라지고 목표 버전이 보여도 해당 앱의 보류는 유지됩니다. 설치가 끝난 것을 확인한 뒤 작업을 저장하고 Windows를 다시 시작하세요. 재시작과 목표 버전 도달이 모두 확인되면 자동으로 보류가 풀립니다.
4. 재부팅이 필요 없다는 종료 기록이 있으면 목표 버전을 확인한 뒤 보류를 해제합니다. 미설치, 이전 버전, 조회 오류, 오래된 기록은 해제 근거가 되지 않습니다. 부팅 시각을 일시적으로 읽지 못했다면 **설치 상태 다시 확인**을 다시 눌러 보세요.
5. 설치 당시 부팅 시각이 끝내 기록되지 않으면 재시작을 자동으로 확인할 수 없습니다. 계속 보류될 때는 Windows의 설치된 앱과 설치 창을 직접 확인하세요. 이전 설치가 끝났고 필요한 재시작도 마쳤을 때만 **앱 이름 보류 해제**를 선택하고 확인란을 체크하세요. 기록 손상·누락 시에는 모든 이전 설치를 확인하고 **보류 기록 재설정**을 사용합니다. 해제 자체로 완료 처리하거나 재설치하지 않습니다. 새 작업에는 다시 선택과 동의가 필요합니다.

기록 위치는 사용자별 `%LOCALAPPDATA%\Dahagorae\install-state`입니다. 설정 백업과 구분하며 `pending.json`에는 앱 ID, 작업 종류·식별자·시각, 이전·목표 버전, 실행 단계, 재부팅 여부와 판별에 필요한 부팅·프로세스 정보만 기록합니다. 설치 명령, 개인 경로, 계정명, 전체 로그를 저장하지 않습니다. 정상 정리 후에는 빈 목록과 잠금 파일이 남을 수 있습니다. 기록을 읽거나 쓸 수 없으면 새 설치를 막으므로 폴더 권한과 여유 공간을 확인하세요. 수동으로 파일을 삭제하지 마세요.

### 배포처와 버전 확인

- **반디집**은 먼저 WinGet으로 `Bandisoft.Bandizip`을 설치·업데이트합니다. 설치 명령이 해시 불일치(`0x8A150011`)로 종료될 때만 작업 내역에 전환 사유를 남기고 `https://bandisoft.app`에서 해당 제품의 x64 설치 파일을 새로 받습니다. WinGet이 거부한 파일을 재사용하거나 다른 주소로 리디렉션하지 않습니다.
  - Windows Authenticode 검사를 통과하고 서명자 이름과 조직이 모두 `Bandisoft International Inc.`여야 합니다. 제품명과 파일 버전을 확인하고 WinGet 제공 버전보다 오래된 파일은 차단합니다. 실행 직전 Windows 등록 상태가 달라졌으면 설치를 보류합니다.
  - [반디집](https://kr.bandisoft.com/bandizip/help/setup_parameter/)은 `/S`로 무인 설치합니다. Windows에서 관리자 승인을 요청할 수 있습니다. 설치 종료 코드와 실제 등록 버전을 확인하고 임시 파일을 정리합니다.
  - 다운로드나 검증에 실패하면 해당 파일을 실행하지 않고 작업 내역에 제품별 공식 페이지 버튼을 표시합니다. 직접 설치했다면 **전체 버전 확인**을 누르세요. 다른 WinGet 오류나 관리자 승인 거부 시 자동으로 다시 설치하지 않습니다.
- 일반 앱과 OBS Studio는 등록된 Windows 앱 설치 관리자와 공식 WinGet 원본을 확인합니다. 배치마다 원본을 한 번 갱신하고 정확한 패키지 ID로 [설치](https://learn.microsoft.com/windows/package-manager/winget/install) 또는 [업데이트](https://learn.microsoft.com/windows/package-manager/winget/upgrade)합니다. 이 PC에 제공되는 버전을 기준으로 하며 Windows 설치 목록과 WinGet의 연결이 불분명하면 **확인 필요**로 남깁니다.
- **네이버 웨일**은 [공식 WinGet 패키지](https://github.com/microsoft/winget-pkgs/tree/master/manifests/n/NAVER/Whale) `NAVER.Whale`로 설치·업데이트합니다. WinGet 조회가 불확실하면 Windows 설치 목록에서 버전을 찾아 표시하고 자동 변경을 보류합니다. 카드 왼쪽 지구본이나 오류 화면의 **웨일 공식 다운로드**를 누르면 [네이버 공식 배포처](https://whale.naver.com/download/)가 열립니다. 직접 설치한 뒤에는 버전을 다시 확인하세요.
- Process Explorer와 Autoruns는 **전체 버전 확인**만 해도 [Microsoft Sysinternals](https://live.sysinternals.com/)의 x64 파일을 임시 폴더로 받아 [Windows 서명](https://learn.microsoft.com/windows/win32/api/wintrust/nf-wintrust-winverifytrust), 배포자, 파일 버전을 확인합니다. 설치 시에만 `%LocalAppData%\Dahagorae\tools`에 저장합니다. 이전 버전의 도구 폴더만 있으면 그 위치를 계속 사용합니다. 다운로드한 도구는 자동 실행하지 않습니다.
- [이음오피스](https://ieumoffice.com/)는 버전 조회 시 Windows 설치 목록만 읽습니다. 직접 선택하고 코드 서명 안내에 별도로 동의하면 [공식 0.14.2 릴리스](https://github.com/pblsketch/ieumoffice/releases/tag/v0.14.2)의 `IeumOffice-Setup-0.14.2.exe`를 받습니다. 크기와 SHA-256을 대조하고 Windows의 다운로드 정책을 거친 뒤 설치 창에서 직접 진행합니다. 종료 후 Windows 설치 목록을 다시 읽어 이음오피스의 제품명과 유효한 버전이 확인돼야 **설치됨**으로 표시합니다. 지정 버전 이상은 재설치하지 않습니다.
- 이음오피스 등록 정보가 없으면 **미설치**, 지정 버전보다 낮으면 **업데이트**, 조회 실패나 버전 누락·충돌은 **확인 필요**입니다. 설치 창이 정상 종료돼도 지정 버전 이상이 확인되지 않으면 **확인 필요**로 남기고 자동으로 재시도하지 않습니다. 기존 Acrobat과 PDF 기본 앱은 변경하지 않습니다.
- 설치 프로그램은 순서대로 실행합니다. 종료 후 설치 버전을 확인해야 완료로 표시합니다. WinGet, 반디소프트 공식 설치 또는 이음오피스가 30분 안에 끝나지 않으면 남은 작업을 중단합니다. 앱에 따라 관리자 승인이나 사용자 입력, 재부팅이 필요할 수 있습니다. 자동 재부팅은 요청하지 않습니다.

### 사용자 추가 목록

실행 파일 옆에 [예시 파일](../catalog.custom.example.json)을 `catalog.custom.json`이라는 이름으로 복사하고 다시 실행합니다. 예시에는 ShareX 한 항목이 들어 있습니다. 기존 파일이 있다면 내용을 먼저 확인한 뒤 필요한 행만 추가하세요.

- UTF-8 JSON으로 작성합니다. 최상위에 배열 또는 `{"apps": [...]}`를 사용할 수 있습니다. 파일은 128 KiB, 목록은 64행까지 읽습니다.
- 필수 값은 정확한 WinGet 패키지 `id` 또는 `wingetId`입니다. `name`, `category`, `description`, `source`는 생략할 수 있으며 지원하는 원본은 `winget`입니다. 설치 URL, 실행 명령, 인수, 빠른 선택 묶음은 지정할 수 없습니다.
- 대소문자만 다른 중복 ID도 한 번만 사용하며 내장 항목이 우선합니다. 형식 오류가 있으면 안내를 표시하고 내장 목록으로 시작합니다. 추가한 항목은 **사용자 추가**에서 직접 선택하고, 설치 확인창에서 실제 패키지 ID를 확인하세요.

### GPU 드라이버

**유틸리티 센터** 또는 **사양 · 자동 검수**에서 **GPU 드라이버**를 누르면 해당 PC에 맞는 선택지를 표시합니다. 내장·외장 GPU를 함께 감지하면 외장 GPU를 우선 안내합니다.

#### NVIDIA GeForce

GTX 10에는 **보안 업데이트**를, GTX 16과 RTX 20·30·40·50에는 **Game Ready**와 **Studio**를 표시합니다. **공식 페이지 열기**를 누르면 기본 브라우저에서 해당 버전의 NVIDIA 상세 페이지가 열립니다. 다하고래는 드라이버를 내려받거나 설치 대기열에 넣지 않습니다.

- 앱 시작과 사양 감지는 로컬에서 처리합니다. 버튼을 눌렀을 때만 [Rust 백엔드](../crates/win-adapter/src/nvidia.rs)가 NVIDIA의 `lookupValueSearch.aspx`에서 시리즈와 제품 ID를 확인합니다. 제품 목록은 실행 중 메모리에 보관하고, 조회할 수 없으면 검증된 정적 ID를 사용합니다. 드라이버 버전은 `AjaxDriverService.php`에서 매번 새로 조회합니다. 제품군·제품·Windows 코드와 고정 검색 옵션을 보내며, 감지한 장치 이름이나 PC 식별자를 보내지 않습니다.
- [GeForce 매핑](../crates/core/src/drivers/nvidia.rs)은 GTX 10·16 / RTX 20·30·40·50의 데스크톱 48종과 노트북 32종을 구분합니다. Ti, SUPER, Ti SUPER, Laptop GPU, Notebook, Max-Q를 구분하며 구형 제품의 이름이 같으면 [PC 유형](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-computersystem)도 확인합니다. Windows 10 x64는 `osID=57`, Windows 11 x64는 `osID=135`입니다.
- 한 번의 조회는 최대 5초만 기다립니다. 통신 오류, 시간 초과, 모델·OS·종류 불일치 또는 필수 결과 누락 시 기존 버전을 지우고 [GeForce 수동 검색](https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm)으로 전환합니다. 확인된 GPU 한 개의 조회가 실패하면 수동 검색 페이지를 바로 엽니다. 여러 GPU가 있으면 각 항목의 링크를 직접 선택합니다.
- 예를 들어 데스크톱 RTX 3060과 Windows 11은 `psid=120`, `pfid=942`, `osID=135`로 조회합니다. 수동 검색 시에는 `GeForce RTX 30 Series | GeForce RTX 3060 | Windows 11`을 선택합니다. RTX 3060 Ti와 RTX 3060 Laptop GPU는 각각 다른 제품입니다.
- [모델이나 OS를 확인하지 못하면](../crates/core/src/drivers.rs) 감지된 이름과 공식 수동 검색을 안내합니다.

#### AMD Radeon과 Intel

- [Radeon 매핑](../crates/core/src/drivers/radeon.rs)은 RX 5000·6000·7000·9000의 데스크톱 제품 38종에서 모델명 접미사와 필요한 경우 메모리 용량까지 맞는 [한국어 모델 페이지](https://www.amd.com/ko/support/downloads/drivers.html/graphics/radeon-rx/radeon-rx-7000-series/amd-radeon-rx-7800-xt.html)를 엽니다. 시리즈만 확실하면 해당 제품군으로, 모바일·APU·기타 라데온은 [AMD 통합 지원](https://www.amd.com/ko/support/download/drivers.html)으로 안내합니다. AMD 드라이버 버전은 수집하지 않습니다.
- Intel은 [공식 안내](https://www.intel.co.kr/content/www/kr/ko/support/articles/000090440/graphics.html)를 제공합니다. 제조사를 알 수 없으면 NVIDIA, AMD, Intel 중에서 선택할 수 있습니다.

## 사양과 자동 검수

**내 PC 감지**를 누르면 각 출처를 최대 10초 동안 조회합니다. **자동 검수**와 **부품별 사양**에서 출처 표시를 켜거나 끌 수 있습니다. 조회 오류는 참고 사항으로 분리합니다. 다른 출처에서 확인한 값을 사용할 수 있으면 원본 오류만으로 경고하지 않습니다.

**종합 결과**는 경고 → 미확인 → 확인 권장 → 안내 → 정상 순으로 가장 우선하는 상태를 사용합니다. 앞의 세 상태는 **출고 전 확인 필요**, 안내만 있으면 **안내 사항 있음**, 모두 정상인 경우 **점검 범위 내 특이사항 없음**입니다. 같은 부품에서 같은 코드로 발생한 문제는 한 번만 셉니다. 기본 설정 7개의 항목 수와 부품별 문제 건수를 합산하지 않습니다.

| 검수 항목 | 판단 기준 |
| --- | --- |
| 메모리 클럭 | 모듈의 SMBIOS 유형과 설정 속도를 함께 봅니다. DDR4 2666 MHz 이하, DDR5 4800 MHz 이하는 확인 권장입니다. |
| 메모리 모듈 구성 | 동일 용량·설정 속도의 2개 또는 4개는 모듈 구성 일치입니다. 1개, 3개 등 홀수 구성 또는 용량·속도가 다르면 확인 권장입니다. 일부 정보가 없으면 미확인으로 두고 이미 확인한 차이는 함께 표시합니다. 실제 채널 모드와 XMP/EXPO 활성 여부는 단정하지 않습니다. |
| 드라이버 | 장치 오류 코드 0·22를 제외하고 28·43은 경고, 다른 오류는 확인 권장입니다. |
| 모니터 | [EnumDisplaySettingsW](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-enumdisplaysettingsw)로 현재 해상도에서 지원되는 최대 주사율과 비교합니다. |
| 미할당 디스크 | [MSFT_Disk](https://learn.microsoft.com/windows-hardware/drivers/storage/msft-disk)의 RAW 상태 또는 최대 연속 미할당 구간이 10,000,000,000바이트 이상이면 경고입니다. |
| 시스템 드라이브 | C 드라이브 여유 공간이 전체의 20% 미만이면 확인을 권장합니다. |
| Secure Boot | 레지스트리 상태가 1이면 정상, 0이면 비활성 안내, 다른 경우는 미확인입니다. |

### 부품 정보 확인

- **RAM**　Windows의 설치 용량과 모든 모듈의 합계가 다르면 두 값과 경고를 표시합니다. 합계를 확정할 수 없으면 미확인입니다. 설치 용량 조회만 실패하면 확인된 모듈 합계로 표시합니다. 속도는 [Win32_PhysicalMemory.ConfiguredClockSpeed](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-physicalmemory) 값을 `MHz (WMI)`로 표기합니다. 실제 동작 클럭을 측정하거나 MT/s로 변환하지 않습니다.
- **GPU**　DXGI와 WMI를 대조합니다. 기본 디스플레이 어댑터, 모델 누락, 조회 실패, 전용 메모리 미확인을 구분합니다. 서로 다른 표기를 같은 모델로 확인해도 두 모델명에 명시된 메모리 용량이 다르면 알려 줍니다. [DXGI 전용 비디오 메모리](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/ns-dxgi-dxgi_adapter_desc1)에 공유 시스템 메모리를 더하지 않습니다. 내장 그래픽의 공유 메모리 사용이나 VRAM 미확인만으로 고장을 판정하지 않습니다.
- **CPU·보드·BIOS**　모델명, 물리 코어와 논리 프로세서 수, 보드 모델과 BIOS 버전을 확인합니다. 지원되는 대체 출처로 보완한 뒤 누락된 항목을 알려줍니다.
- **저장장치**　물리 디스크 전체 용량을 표시합니다. 1 GB는 10억 바이트, 1 GiB는 1,073,741,824바이트입니다. [MSFT_PhysicalDisk.MediaType](https://learn.microsoft.com/en-us/windows-hardware/drivers/storage/msft-physicaldisk)의 3은 HDD, 4는 SSD이며 그 밖은 미확인입니다. 연결 인터페이스인 NVMe를 저장 방식에서 추정하지 않습니다.

장치 관리자·디스플레이 설정·디스크 관리는 사용자가 버튼을 누를 때만 열립니다. [실제 화면과 같은 판정 데이터로 만든 예시](screenshots/inspection.png)

## 안전 마무리

**새로 고침 → 항목 선택 → 선택 항목 적용 → 변경 전후 비교 → 확인 후 적용** 순서로 진행합니다. 펼침 버튼으로 실제 경로와 형식을 확인하세요. 값 없음과 숫자 0은 구분합니다. 읽기 실패나 형식 오류가 있으면 해당 항목 전체를 제외합니다. 이미 같은 값은 쓰지 않습니다.

- 공통 4개는 파일 확장자 표시, 시작 메뉴 추천·광고 끄기, 위젯 숨기기, 작업표시줄 검색 아이콘입니다.
- GPU 종류와 관계없이 공통 항목만 사용합니다. Ryzen은 균형 조정 유지 안내를 표시합니다. 전원 옵션, Windows Update, Defender, 서비스, 네트워크는 변경하지 않습니다.
- **Windows 복원 지점 생성**은 기본 선택입니다. 복원 지점을 요청한 경우에만 전용 관리자 작업을 시작합니다. 7개 사용자 레지스트리 값은 원래 계정에서 처리합니다. Windows가 [최근 복원 지점을 재사용](https://learn.microsoft.com/windows/win32/api/srrestoreptapi/nf-srrestoreptapi-srsetrestorepointw)하거나 새 지점을 확인할 수 없으면 설정 변경을 중지합니다.
- 쓰기 전에 현재값을 다시 읽고 실행 폴더에 `backup_YYYYMMDD_HHMMSS.json`을 새로 만듭니다. 불가능하면 `%LocalAppData%\Dahagorae\backups`를 사용하며 같은 이름에는 일련번호를 붙입니다. 백업을 저장하고 다시 읽어 검증할 수 없으면 적용하지 않습니다. 이전 버전의 로컬 백업은 기존 위치에서 읽을 수 있습니다.
- 적용 후 실제 값을 다시 읽습니다. 중간 오류가 나면 시도한 값을 역순으로 비교해 목표값이 남아 있는 항목을 원복합니다. 다른 프로그램이 제3의 값으로 변경한 항목은 덮어쓰지 않습니다. **복구 확인 필요**가 보이면 변경 후 값과 백업을 확인하세요.
- **백업 복원**에서는 이 PC와 계정에서 직접 만든 백업을 선택하세요. v0.2의 버전 2 JSON 형식을 지원합니다. 과거 백업에 게임 모드, HAGS, 마우스 가속 항목이 섞여 있어도 이 값은 복원하지 않습니다. 파일 유효성 검사로 백업을 만든 사람을 인증할 수는 없습니다. **복원 미리보기**에서 현재값과 목표를 보고 **백업 복원 적용**을 누릅니다. 원래 값이 없으면 해당 값만 제거합니다. 복원 직전 상태도 백업합니다.

## 출고 카드

사양 감지 후 **출고 카드 보기**를 누르세요. 카드의 시각은 해당 감지를 완료한 PC의 로컬 시각입니다. 복사할 때 바뀌지 않습니다. 자동 판정 아래 **사용자 작성** 영역에 최대 160자(UTF-16 기준)를 추가할 수 있습니다. 비어 있는 줄과 각 줄 앞뒤 공백은 정리합니다. 메모는 종합 판정에 영향을 주지 않습니다.

메모가 있을 때 **다시 감지**를 누르면 유지·비우기·취소를 선택합니다. 비우기를 선택해도 새 결과를 받아야만 메모를 지웁니다. 재감지에 실패하면 현재 세션에서 초안을 유지하고 이전 카드 복사를 막습니다. 새 결과와 메모 검증이 끝날 때까지 복사할 수 없습니다. 메모는 앱 종료 시 사라집니다.

- **이미지 복사 (PNG)**는 오른쪽 위에 [고래 마크](../assets/icon.svg)와 **다하고래**가 들어간 카드만 PNG와 Windows 비트맵으로 제공합니다.
- **텍스트 복사**는 `【 🐋 다하고래 · PC 출고 카드 】`로 시작하는 유니코드 텍스트를 제공합니다.

두 형식은 같은 부품 경고·미확인, 종합 결과, 감지 일시와 버전을 표시합니다. 검수 범위는 Windows 기본 설정과 부품 정보입니다. 온도·부하·하드웨어 안정성 테스트를 수행하지 않습니다. 이미지 크기 제한을 넘으면 내용을 자르지 않고 텍스트 복사를 안내합니다.

기본 설정에 주의 사항이 있으면 낮게 설정된 주사율의 현재·최대 값, 드라이버 미설치나 장치 오류 코드 등 공유 가능한 근거를 표시합니다. 카드에 장치별 이름과 Windows 내부 오류 원문은 넣지 않습니다.

사양 결과와 메모를 자동 저장하거나 외부로 전송하지 않습니다. PC 이름, 계정, 시리얼, MAC 주소 필드를 요청하지 않으며 장치별 오류 이름과 설정 경로를 카드에서 제외합니다. 식별자로 보이는 메모는 복사를 막습니다. 모든 이름과 개인정보를 자동 판별할 수 없으므로 공유 전 내용을 확인하세요. [Windows 클립보드 기록·동기화 제외 표시](https://learn.microsoft.com/windows/win32/dataxchg/clipboard-formats#cloud-clipboard-and-clipboard-history-formats)를 넣어 복사합니다. 타사 클립보드 관리자가 이를 따르는지는 보장할 수 없습니다.

## 빌드와 테스트

빌드에는 x64 MSVC용 Rust 1.92 이상과 Cargo, MSVC C++ 도구와 Windows SDK, Node.js와 npm이 필요합니다. 테스트에는 rustfmt와 Clippy도 필요합니다. [검증 환경](../verification/RESULTS.md)의 버전을 기준으로 했습니다. 기본 작업 위치는 프로젝트 루트입니다. `ui` 의존성이 없는 경우 `npm --prefix ui ci`로 준비할 수 있습니다.

| 명령 | 동작 |
| --- | --- |
| `.\build.cmd preflight` | Rust, Cargo, Node, npm, MSVC 링커를 먼저 확인합니다. |
| `.\build.cmd` | 필요한 경우 `npm ci`를 거쳐 배포용 빌드와 검사를 실행합니다. 검사에 통과한 `Dahagorae.exe`를 루트에 복사합니다. 실행 중인 다하고래를 먼저 닫으세요. |
| `npm --prefix ui run release` | 배포용 빌드와 검사를 실행하고 `target\release\Dahagorae.exe`를 만듭니다. 루트 파일은 유지합니다. |
| `cargo test --workspace` | 전체 Rust 테스트를 실행합니다. 외부 배포처를 사용하는 검사는 별도로 실행합니다. |
| `npm test` · `npm run build` | `ui` 폴더에서 React 테스트와 TypeScript 검사, Vite 빌드를 실행합니다. |
| `npm --prefix ui run tauri -- build --no-bundle` | 프로젝트에 포함된 Tauri CLI의 일반 빌드입니다. 배포용 경로 재지정과 EXE 검사를 생략하므로 배포 시에는 `.\build.cmd`를 사용하세요. |
| `npm --prefix ui run samples` | Chrome 또는 Edge의 별도 임시 프로필에서 [모의 화면과 카드](screenshots/README.md)를 다시 만듭니다. 실제 사양 조회·설치·클립보드 쓰기를 하지 않습니다. |
| `cargo test --locked -p dahagorae-core` | Windows API 없이 순수 도메인과 모의 포트만 테스트합니다. |
| `.\build.cmd test` | 전체 Rust 테스트, Clippy, 포맷 검사, React 테스트, TypeScript 및 Vite 빌드를 실행합니다. |
| `cargo test --locked -p win-adapter --lib live_nvidia_driver_pages_only -- --ignored --nocapture` | 지원되는 PC에서 실제 GPU와 OS를 읽고 해당 드라이버 버전과 상세 주소를 검사합니다. 브라우저를 열거나 설치 파일을 받지 않습니다. |
| `cargo test --locked -p win-adapter --lib live_nvidia_gtx10_gtx16_rtx20_results -- --ignored --nocapture` | 데스크톱·노트북 7가지 조합으로 NVIDIA 실시간 제품 ID, 정적 ID, 보안 업데이트 또는 Game Ready·Studio 결과를 대조합니다. |
| `cargo test --locked -p win-adapter --lib live_bandisoft_download_only -- --ignored --nocapture` | 반디집을 조회하고 WinGet으로 임시 다운로드합니다. 해시 불일치 시 전환 여부와 오류 표시를, 통과 시 배포자와 버전을 검사합니다. 설치 프로그램은 실행하지 않습니다. |
| `cargo test --locked -p win-adapter --lib live_bandisoft_signed_dry_run -- --ignored --nocapture` | 반디집 공식 파일을 직접 받아 Windows 서명·제품·버전, 다른 제품이나 불완전한 파일의 거부, 실행 경로와 `/S`, 임시 파일 삭제를 확인합니다. 설치 프로그램은 실행하지 않습니다. |
| `cargo test --locked -p win-adapter --lib live_nvidia_series_samples -- --ignored --nocapture` | 10개 모의 모델·OS 조합으로 NVIDIA 응답을 조회하고 검증합니다. |
| `cargo test --locked -p win-adapter --lib live_obs_and_office_read_only -- --ignored --nocapture` | 원본 갱신을 요청하지 않고 OBS Studio와 이음오피스 상태만 조회합니다. |
| `cargo test --locked -p win-adapter --lib live_whale_read_only -- --ignored --nocapture` | WinGet 원본 갱신 없이 웨일의 제공 버전과 Windows 설치 정보를 확인합니다. |
| `.\build.cmd live` | 실기기 사양과 설정을 읽고, Microsoft 도구와 이음오피스 설치 파일을 임시로 받아 무결성을 검사합니다. 콘솔에 이 PC의 사양과 설치 버전이 표시됩니다. |
| `npm --prefix ui run desktop` | `npm --prefix ui ci`로 의존성을 준비한 뒤 개발 창과 Vite를 실행합니다. |
| `npm --prefix ui run notices` | 잠금 파일이나 Rust 도구 버전 변경 후 로컬 Cargo·npm 패키지와 rust-docs에서 [앱 고지](../assets/notices.json) 및 [도구 고지](../assets/toolchain-notices.json)를 갱신합니다. `npm --prefix ui run notices -- --check`로 파일을 쓰지 않고 비교할 수 있습니다. |

### 배포용 빌드

[릴리스 스크립트](../ui/scripts/release.mjs)는 해당 빌드에서만 Rust 경로를 재지정합니다. Tauri의 개발 주석과 메뉴 오류 메시지에 포함된 저장소 링크는 `target/release-inputs`의 빌드용 사본에서 제거합니다. Cargo 캐시와 앱의 오픈소스 고지, 이음오피스의 지정 배포처 및 SHA-256 검증은 유지합니다.

[배포 검사](../ui/scripts/check-release.mjs)는 서명 전 EXE의 읽기 전용 데이터에서 Rust 표준 라이브러리의 가상 경로 접두사만 같은 길이로 교체합니다. 이어서 전체 바이트에서 로컬 경로, PDB 참조와 저장소 도메인을 ASCII와 UTF-16LE로 검사합니다. 코드 서명은 이 과정이 끝난 뒤에 해야 합니다. 배포 ZIP에는 검사한 EXE 하나만 넣습니다.

새 식별자는 `app.dahagorae.desktop`입니다. 새 WebView2 프로필이 없고 기존 `kr.dahagorae.desktop` 프로필이 있으면 기존 테마를 이어서 씁니다. 백업 폴더의 위치와 파일 형식은 그대로입니다.

### 코드 구조

- [crates/core](../crates/core/src/lib.rs)에는 사양 모델, 검수, 프리셋, 변경 비교·백업·복원, 앱 카탈로그와 대기열, GPU 모델별 드라이버 안내가 있습니다. Windows 또는 Tauri 의존성은 없습니다.
- [crates/win-adapter](../crates/win-adapter/src/lib.rs)가 MS 공식 `windows` 크레이트와 WMI를 이용해 조회, 레지스트리, 복원 지점, 관리자 워커, WinGet·GitHub·직접 다운로드, 클립보드를 구현합니다.
- [src-tauri](../src-tauri/src/main.rs)는 Tauri v2 단일 창과 `--admin-worker` 분기, 중복 작업 방지, [IPC 명령 및 진행 이벤트](../src-tauri/src/commands.rs)를 담당합니다. 웹뷰에서 임의의 명령줄, URL, 레지스트리 경로를 지정할 수 없습니다.
- [ui](../ui/src/App.tsx)는 React, TypeScript, Vite로 만든 네 탭입니다. 화면 설정 중 테마만 로컬에 보관합니다. 버전 배지와 로고를 누르면 앱 정보와 포함된 라이선스를 볼 수 있습니다.
