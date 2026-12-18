# 외부 프로그램과 배포처

[다하고래](../README.md)는 아래 제3자 프로그램의 설치 파일을 포함하지 않습니다. 각 제품의 저작권과 상표권은 해당 권리자에게 있으며 사용 조건은 각 배포처의 약관을 따릅니다. 이 목록은 공식 배포처를 확인하기 위한 안내입니다. 다하고래의 MIT 라이선스는 외부 프로그램에 적용되지 않습니다.

## 기본 목록 16종

[내장 카탈로그](../crates/core/src/catalog.rs)에 있는 ID를 기준으로 정리했습니다. WinGet 항목은 사용자가 작업을 시작하면 해당 ID로 설치·업데이트를 요청합니다. 링크는 제품의 공식 사이트나 다운로드 안내 페이지입니다.

| 앱 | 원 제작자 / 공식 배포 URL | 설치 경로 또는 WinGet ID |
| --- | --- | --- |
| 반디집 | [반디소프트](https://kr.bandisoft.com/bandizip/) | `Bandisoft.Bandizip` |
| 카카오톡 | [카카오](https://www.kakaocorp.com/page/service/service/KakaoTalk) | `Kakao.KakaoTalk` |
| 반디뷰 | [반디소프트](https://kr.bandisoft.com/bandiview/) | `Bandisoft.BandiView` |
| 네이버 웨일 | [NAVER](https://whale.naver.com/download/) | `NAVER.Whale` |
| Discord | [Discord](https://discord.com/download) | `Discord.Discord` |
| Steam | [Valve](https://store.steampowered.com/about/) | `Valve.Steam` |
| CPU-Z | [CPUID](https://www.cpuid.com/softwares/cpu-z.html) | `CPUID.CPU-Z` |
| GPU-Z | [TechPowerUp](https://www.techpowerup.com/gpuz/) | `TechPowerUp.GPU-Z` |
| HWiNFO | [REALiX](https://www.hwinfo.com/download/) | `REALiX.HWiNFO` |
| CrystalDiskInfo | [Crystal Dew World](https://crystalmark.info/en/software/crystaldiskinfo/) | `CrystalDewWorld.CrystalDiskInfo` |
| CrystalDiskMark | [Crystal Dew World](https://crystalmark.info/en/software/crystaldiskmark/) | `CrystalDewWorld.CrystalDiskMark` |
| Git | [Git for Windows](https://git-scm.com/install/windows) | `Git.Git` |
| 이음오피스 | [pblsketch · 이음오피스](https://ieumoffice.com/) | 개별 동의 후 [v0.14.2 공식 릴리스](https://github.com/pblsketch/ieumoffice/releases/tag/v0.14.2) |
| Process Explorer | [Microsoft Sysinternals](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer) | Microsoft 서명을 확인하는 x64 포터블 도구 |
| Autoruns | [Microsoft Sysinternals](https://learn.microsoft.com/en-us/sysinternals/downloads/autoruns) | Microsoft 서명을 확인하는 x64 포터블 도구 |
| OBS Studio | [OBS Project](https://obsproject.com/download) | `OBSProject.OBSStudio` |

## 외부 연결과 동의

- **이음오피스**는 프리셋이나 전체 선택에 포함되지 않습니다. 버전 확인은 로컬 설치 목록만 읽습니다. 사용자가 사이트 버튼을 누르면 외부 브라우저에서 공식 사이트가 열립니다. 설치 파일은 직접 체크하고 서명이 없는 지정 파일에 별도로 동의한 경우에만 다운로드합니다. `IeumOffice-Setup-0.14.2.exe`의 [크기 및 SHA-256](../crates/win-adapter/src/office.rs)을 검사한 뒤 자체 설치 창을 엽니다.
- **반디뷰·반디집**은 WinGet 설치 또는 업데이트가 해시 불일치로 실패할 때만 공식 HTTPS 파일을 새로 받아 [배포자·제품·버전을 검증](../crates/win-adapter/src/winget/bandisoft.rs)합니다. 다른 업체에는 이 경로를 사용하지 않습니다.
- **포터블 도구** 두 종은 버전 확인 중에도 Microsoft에서 임시 파일을 받습니다. 선택한 경우에만 검증된 파일을 도구 폴더에 저장하며, 실행은 사용자에게 맡깁니다.
- **GPU 드라이버**는 사용자가 요청할 때 [NVIDIA](https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm), [AMD](https://www.amd.com/ko/support/download/drivers.html), [Intel](https://www.intel.co.kr/content/www/kr/ko/support/articles/000090440/graphics.html)의 공식 안내에 연결합니다. 다하고래가 드라이버를 설치하지 않습니다.

## 코드에 포함된 구성 요소

라이브러리, 글꼴, 아이콘과 WebView2 관련 고지는 [구성 요소별 라이선스](../assets/notices.json)와 [WebView2 고지](../ui/scripts/webview2-LICENSE.txt)를 참조하세요. 앱 안에서는 로고나 버전 배지를 눌러 확인할 수 있습니다.
