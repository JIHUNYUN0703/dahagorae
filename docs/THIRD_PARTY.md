# 다하고래와 외부 프로그램의 라이선스

**다하고래 v0.3.1 HF3 · Windows x64 · 2026-12-21 확인**

다하고래는 개인 개발자가 무료로 공개하는 범용 Windows 유틸리티입니다. [다하고래의 MIT 라이선스](../LICENSE)는 다하고래 소스에 적용됩니다. 외부 앱의 약관, 상표권, 설치 권한과 재배포 조건은 각 제작자가 정합니다. 이 문서는 제품 선택을 돕는 검토 기록이며 특정 사용·납품의 적법성을 보장하지 않습니다.

## 실제 동작과 권한의 구분

- **내장 목록 16종** · [카탈로그](../crates/core/src/catalog.rs)에서 HWiNFO 한 자리만 HWMonitor Free로 바꿨습니다. 기본 필수 6종, PC 점검 5종, 개별 선택 5종입니다. 기존 15종의 배포처, 프리셋, 설치·업데이트·재시도 동작과 사용자 추가 목록을 유지합니다. 교체는 다하고래의 제품 선택이며 설치된 HWiNFO를 삭제하지 않습니다.
- **안내와 동의** · 앱 정보의 **외부 프로그램 이용 조건**과 작업 확인창에 [요약과 공식 링크](../assets/utility-terms.json)를 표시합니다. 링크는 누를 때만 열리고, 링크를 열어도 동의나 작업 시작이 이루어지지 않습니다. 기존의 선택 앱·WinGet 원본 동의와 이음오피스의 별도 동의를 그대로 사용합니다. 조건이 맞지 않거나 대신 동의할 권한이 없으면 해당 앱을 선택하지 마세요. 안내를 이유로 실행을 차단하거나 수동 전용으로 바꾸지 않습니다.
- **실제 설치 경로** · 설치 파일을 다하고래 EXE에 넣지 않습니다. 13종은 각 단말에서 WinGet으로, 이음오피스는 지정한 공식 릴리스에서, 포터블 2종은 Microsoft에서 받습니다. 단말에서 공식 파일을 직접 받는 행위, 매장 내부 사용, 고객에게 설치한 PC를 전달하는 행위, USB·복제 이미지·설치 파일을 재배포하는 행위는 권한을 따로 확인해야 합니다.
- **판단 기준** · 제3자의 약관상 명시적인 제한과 제작자가 답하지 않은 사항을 구분했습니다. ‘미확인’은 허가나 금지로 단정할 근거가 부족하다는 뜻입니다. 아래 권리 표에서 ‘조건부’는 고지·소스·계약 등 제품별 의무를 뜻하며 앱 내부의 작동 제한을 뜻하지 않습니다.

## 16종과 기존 HWiNFO의 사용 조건

모든 행의 확인일은 2026-12-21입니다. 버전은 로컬 Microsoft WinGet 원본 색인 `2026.1220.247.24`의 당시 비교값 또는 지정판입니다. 실제 설치 상태나 앞으로 받을 버전을 보증하지 않습니다. 포터블 2종의 버전은 색인 참고값이며 앱은 받은 파일의 서명과 버전을 따로 확인합니다. 공식 EULA·LICENSE·고지의 원문을 우선했고 제품 페이지와 담당자 답변은 별도로 표시합니다.

| 내장 앱 · 참고 버전 / 공식 원문 | 개인 무료 사용 | 기업·매장 업무 | 고객 PC 사전설치·인도 | 설치본 재배포 / 추가 확인 |
| --- | --- | --- | --- | --- |
| [반디집 Standard 8.02](https://kr.bandisoft.com/bandizip/eula/eula.kr.pdf) · 독점 무료판 | 가능 | [기업 사용 가능](https://kr.bandisoft.com/bandizip/help/license-policy/) | OEM 권한 미확인 | 제1조 ⑷, 제2조 ⑶⑷. 임의 복제·배포 및 변경 배포에는 서면 승인 필요 |
| [카카오톡 26.11.0.5380](https://www.kakao.com/policy/terms?lang=ko&type=ts) · 통합서비스 약관 | 개인 사용 | 사용권은 개인에게 부여, 업무 대행 범위 미확인 | 양도 불가, 제공 권한 미확인 | 제6조 ⑥과 이용자 의무 11호. 동의 없는 복제·배포 제한. 개인의 업무 연락 전체를 금지한다고 단정하지 않음 |
| [반디뷰 8.06 평가판](https://kr.bandisoft.com/bandiview/eula/eula.kr.pdf) · 독점 평가판 | 가정·비영리 | 기업은 구매 전 평가 최대 7일. 상시 업무는 [유료판 정책](https://kr.bandisoft.com/bandiview/help/license-policy/) 확인 | 평가 목적 외 허가 미확인 | 서면 승인 없이 임의 복제·배포 제한 |
| [네이버 웨일 5.41.429.8](https://policies.whale.naver.com/ko/terms) · 독점 무료 사용권 | 가능 | 자체 사용 가능하다는 [공식 담당자 안내](https://forum.whale.naver.com/topic/27290/) | 제3자 제공 제한 | 데스크톱 약관 제1~3조. 유·무상 제공·배포·판매 금지. Chromium 라이선스와 구분 |
| [Discord 1.0.9275](https://discord.com/terms) · 서비스 약관 | 서비스 접속용 | 조직 이용과 클라이언트의 개인 사용권 구분 | 양도·재허여 불가 | License to our software 조항상 무단 복제·배포 제한 |
| [Steam 2.10.91.91](https://store.steampowered.com/subscriber_agreement/?l=koreana) · 구독자 계약 | 클라이언트 개인용 | 2.A에 따른 별도 허용이 없으면 비상업. [PC Café](https://partner.steamgames.com/pccafe) 별도 | 일반 OEM 허가 미확인 | 서면 승인 및 개별 구독 조건 확인. 게임별 라이선스 별도 |
| [CPU-Z 3.02.1](https://www.cpuid.com/softwares/cpu-z.html) · 독점 무료 EULA | 가능 | 개인·법인 사용 가능 | 원본 사용·배포 허여, 고객 계약 별도 | 설치본에 포함된 EULA 제1조. 원본 배포 허여, 사이트 이용 조건은 아래 참조 |
| [GPU-Z 2.72.0](https://www.techpowerup.com/gpuz/) · 독점 무료 | 가능 | 개인·상업 사용 가능 | 상업 패키지 동봉 제한 | 공식 제품 페이지 Enterprise Licensing. 상업 패키지에 포함한 재배포 금지, 별도 허가 문의 |
| **[HWMonitor Free 1.68](https://download.cpuid.com/hwmonitor/hwm_readme.pdf#page=7)** · 독점 무료 EULA | 가능 | 개인·법인 사용 가능 | 원본 사용·배포 허여, 고객 계약 별도 | 제1조. 원본 사용·배포 허여. [유료 PRO 계약](https://www.cpuid.com/softwares/hwmonitor-pro/eula.html)과 분리 |
| [CrystalDiskInfo Standard 9.9.5](https://crystalmark.info/en/software/crystaldiskinfo/crystaldiskinfo-license/) · 본체 MIT | 가능 | 통상 사내 이용 가능. 포함 DLL의 기능·결과 판매는 별도 확인 | 구성품별 조건부 | MIT 고지 보존. AMD_RC2t7와 JMicron의 추가 조건은 아래 참조 |
| [CrystalDiskMark Standard 9.0.3](https://crystalmark.info/en/software/crystaldiskmark/crystaldiskmark-license/) · MIT | 가능 | 가능 | 고지 보존 조건부 | 원본과 구성물 고지 보존. 별도 테마판 권리 미확인 |
| [Git for Windows 2.56.1.2](https://github.com/git-for-windows/git/blob/v2.56.1.windows.2/COPYING) · 본체 GPLv2 | 가능 | 가능 | 소스·고지 조건부 | 본체와 Bash·MSYS2 등 각각의 고지와 대응 소스 의무 확인 |
| [이음오피스 0.14.2](https://github.com/pblsketch/ieumoffice/blob/v0.14.2/LICENSE) · Apache-2.0 | 가능 | 가능 | 구성품별 조건부 | 원문 및 [NOTICE](https://github.com/pblsketch/ieumoffice/blob/v0.14.2/NOTICE) 보존, 상표권 별도 |
| [Process Explorer 17.21](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer) · [Sysinternals](https://learn.microsoft.com/en-us/sysinternals/license-terms) | 가능 | 자체·지원 장비 가능, 상용 소프트웨어 호스팅 금지 | 지원 활동과 납품 구분, 양도 허가 미확인 | [배포 라이선스 미제공](https://learn.microsoft.com/en-us/sysinternals/license-faq) |
| [Autoruns 14.31](https://learn.microsoft.com/en-us/sysinternals/downloads/autoruns) · [Sysinternals](https://learn.microsoft.com/en-us/sysinternals/license-terms) | 가능 | 자체·지원 장비 가능, 상용 소프트웨어 호스팅 금지 | 지원 활동과 납품 구분, 양도 허가 미확인 | [배포 라이선스 미제공](https://learn.microsoft.com/en-us/sysinternals/license-faq) |
| [OBS Studio 33.0.3](https://github.com/obsproject/obs-studio/blob/33.0.3/COPYING) · GPLv2 기준 | 가능 | 가능 | 소스·고지 조건부 | 플러그인·코덱·상표·재링크 조건도 확인 |

**교체 전 항목** · [HWiNFO64 8.60 non-Pro 약관](https://www.hwinfo.com/files/license.pdf)은 비상업 사용을 무료로 허용하며, 상업 환경에서는 평가 목적으로 14일만 허용합니다. 번들에는 명시적 승인도 필요합니다. 납품과 대리 무인 설치 권한은 미확인입니다. [Pro·32비트판의 조건](https://www.hwinfo.com/licenses/)과 구분해야 합니다. 다하고래는 내장 목록에서 이 한 제품만 교체했습니다.

## 기본 목록 16종

제품 소개나 다운로드 주소와 약관 전문은 다를 수 있습니다. 아래에는 제작자와 배포처를, 위의 표에는 사용 권한을 확인한 근거를 정리했습니다.

<details>
<summary>제품별 공식 배포처와 설치 경로 보기</summary>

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
| HWMonitor Free | [CPUID](https://www.cpuid.com/softwares/hwmonitor.html) | `CPUID.HWMonitor` |
| CrystalDiskInfo | [Crystal Dew World](https://crystalmark.info/en/software/crystaldiskinfo/) | `CrystalDewWorld.CrystalDiskInfo` |
| CrystalDiskMark | [Crystal Dew World](https://crystalmark.info/en/software/crystaldiskmark/) | `CrystalDewWorld.CrystalDiskMark` |
| Git | [Git for Windows](https://git-scm.com/install/windows) | `Git.Git` |
| 이음오피스 | [pblsketch · 이음오피스](https://ieumoffice.com/) | 개별 동의 후 [v0.14.2 공식 릴리스](https://github.com/pblsketch/ieumoffice/releases/tag/v0.14.2) |
| Process Explorer | [Microsoft Sysinternals](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer) | Microsoft 서명을 확인하는 x64 포터블 도구 |
| Autoruns | [Microsoft Sysinternals](https://learn.microsoft.com/en-us/sysinternals/downloads/autoruns) | Microsoft 서명을 확인하는 x64 포터블 도구 |
| OBS Studio | [OBS Project](https://obsproject.com/download) | `OBSProject.OBSStudio` |

</details>

드라이버 안내는 [NVIDIA](https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm), [AMD](https://www.amd.com/ko/support/download/drivers.html), [Intel](https://www.intel.co.kr/content/www/kr/ko/support/articles/000090440/graphics.html) 공식 페이지로 연결합니다.

## 실행 방식과 자동화의 한계

- **WinGet** · [설치](https://learn.microsoft.com/en-us/windows/package-manager/winget/install)·[업데이트](https://learn.microsoft.com/en-us/windows/package-manager/winget/upgrade) 명령은 동의 후 `--id`, `--exact`, `--source winget`, `--silent`, `--accept-package-agreements`, `--accept-source-agreements`, `--disable-interactivity`를 사용합니다. 두 수락 옵션은 패키지와 원본의 약관에 대한 수락 의사를 WinGet에 전달합니다. [Microsoft 매니페스트 정책](https://github.com/microsoft/winget-pkgs/blob/master/doc/Policies.md#manifest-agreements)상 제3자 사용권은 각 제공자에게서 받습니다. 명령 옵션이 OEM 권한이나 업체의 일괄 대리 동의 권한까지 부여하지 않습니다. 사용자 추가 앱에도 같은 확인 절차가 적용되며 임의 URL을 약관 링크로 받지 않습니다.
- **반디소프트** · WinGet 해시 불일치 `0x8A150011`일 때만 공식 배포처에서 다시 받고 [서명·서명자·제품명·버전](../crates/win-adapter/src/winget/bandisoft.rs)을 확인한 뒤 [반디집](https://kr.bandisoft.com/bandizip/help/setup_parameter/)·[반디뷰](https://kr.bandisoft.com/bandiview/help/setup_parameter/)의 `/S`를 사용합니다. 기술적 지원과 상업적 사용 허가는 별개입니다.
- **포터블·문서 도구** · Process Explorer와 Autoruns는 버전 조회 때도 [Microsoft](https://live.sysinternals.com/) 파일을 임시로 받고 검증합니다. 선택한 경우에만 도구 폴더에 저장하며 자동 실행하지 않습니다. 이음오피스는 버전 조회 시 로컬 목록만 읽고 별도 확인 후 대화형 설치 창을 엽니다.
- **외부 서비스** · Git·OBS·이음오피스 등의 릴리스 다운로드는 [GitHub 사용 정책](https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies)과 저장소별 라이선스에 따릅니다. 표준 Crystal 패키지의 [SourceForge 명령줄 다운로드 안내](https://sourceforge.net/p/forge/documentation/Downloading%20files%20via%20the%20command%20line/)는 취득 방법을 설명합니다. 과도한 자동 요청, 재호스팅, 상업적 일괄 배포에 대한 별도 포괄 허가는 확인하지 않았습니다.
- **GPU 드라이버** · 사용자가 버튼을 누르면 NVIDIA의 모델·버전 조회 서비스를 사용합니다. [NVIDIA 사이트 약관](https://www.nvidia.com/en-us/about-nvidia/terms-of-service/) 제3조에 상업 목적 제한이 있습니다. 그 약관의 별도 조회 엔드포인트 적용 범위 및 기업 자동 조회 허가는 미확인입니다. [AMD](https://www.amd.com/en/legal/terms-and-conditions.html)·[Intel](https://www.intel.com/content/www/us/en/legal/terms-of-use.html)은 공식 페이지 링크로 안내합니다. 드라이버 파일을 번들하거나 자동으로 설치하지 않습니다. 드라이버 자체의 별도 약관은 대상 사용자가 확인해야 합니다.

## 원문 대조와 구성품별 주의 사항

- **CPUID** · [CPU-Z 공식 설치본](https://www.cpuid.com/softwares/cpu-z.html)의 `cpuz_eula.txt`(파일 SHA-256 `D33F8C08A5DB0771D197DB4BFB6BA68D559E0A3B8855B7D58B845317EDF725D1`)에서 개인과 단일 법인의 사용·배포 허여, 재산권 유보와 업데이트별 조건을 확인했다. 제품 소개 URL은 EULA 전문이 아니다. [HWMonitor Free](https://www.cpuid.com/softwares/hwmonitor.html)의 [공식 문서 7~10쪽](https://download.cpuid.com/hwmonitor/hwm_readme.pdf#page=7)도 별도로 확인했다. [WinGet 1.68 설치 정보](https://github.com/microsoft/winget-pkgs/blob/master/manifests/c/CPUID/HWMonitor/1.68/CPUID.HWMonitor.installer.yaml)의 ID는 `CPUID.HWMonitor`, 설치 파일은 `hwmonitor_1.68.exe`다. [등록 메타데이터](https://github.com/microsoft/winget-pkgs/blob/master/manifests/c/CPUID/HWMonitor/1.68/CPUID.HWMonitor.locale.en-US.yaml)의 LicenseUrl은 유료 PRO로 잘못 연결되므로 Free의 근거로 쓰지 않는다. [사이트 약관 No Automated Querying](https://www.cpuid.com/terms-of-service.html)상 사전 동의 없는 자동 요청이 제한된다. 이 조항이 WinGet의 단말별 파일 요청에 어떻게 적용되는지, 업체의 무인 대량 설치가 허용되는지는 미확인이다. 다하고래가 CPUID 웹페이지를 자동 수집하지는 않는다. 일반 WinGet 경로로 `CPUID.CPU-Z`와 `CPUID.HWMonitor`를 요청한다.
- **Crystal 계열** · [Mark 9.0.3 표준 ZIP](https://sourceforge.net/projects/crystaldiskmark/files/9.0.3/)과 [Info 9.9.5 표준 ZIP](https://sourceforge.net/projects/crystaldiskinfo/files/9.9.5/)의 `License/`를 열어 확인했다. Mark의 `COPYRIGHT.txt`와 [DiskSpd](https://github.com/microsoft/diskspd/blob/master/LICENSE), PolyHook 2, win32-darkmode, win32-custom-menubar-aero-theme은 저작권·허가문·면책을 유지한다. 본체 MIT에는 소스 제공 의무가 없다. Info에는 NVMeInterpreter, SlotSpeedGetter, MailKit, MimeKit, GCC 런타임 예외 등이 추가된다. 특히 `AMD_RC2t7.COPYRIGHT-en.txt` 20230618A 제4~6조는 원본의 파일명·버전·해시·라이선스 동봉, 단품 재배포 제한과 기능·데이터·출력 자체를 판매할 경우의 별도 계약을 규정한다. JMB/JMS DLL에 관한 하위 배포권도 확인되지 않았다. 두 제품 모두 기존 WinGet 경로로 유지한다. ZIP과 WinGet 설치 EXE의 구성품 일치까지 실측하지 않았다. 설치 후 전달하려면 해당 설치판의 고지를 다시 확인한다.
- **Git** · [본체 COPYING](https://github.com/git-for-windows/git/blob/v2.56.1.windows.2/COPYING), [Windows 배포 라이선스](https://github.com/git-for-windows/build-extra/blob/main/LICENSE.txt), [인스톨러 구성](https://github.com/git-for-windows/build-extra/blob/main/installer/install.iss) 및 [해당 릴리스](https://github.com/git-for-windows/git/releases/tag/v2.56.1.windows.2)를 확인했다. 본체는 별도 선언이 없으면 GPLv2 전용이다. Bash, MSYS2 런타임의 GPL 계열 의무, [Git LFS](https://github.com/git-lfs/git-lfs/blob/main/LICENSE.md)의 MIT 및 Go 의존성, [GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/LICENSE), [OpenSSL](https://openssl-library.org/source/license/index.html) 등 실제 동봉본의 조건까지 준비한다. 다하고래 실행, 사양 감지, WinGet 호출, 배포 EXE에 Git 설치가 필요하지 않다.
- **OBS** · [COPYING](https://github.com/obsproject/obs-studio/blob/33.0.3/COPYING)은 GPLv2, [일부 파일](https://github.com/obsproject/obs-studio/blob/33.0.3/libobs/obs.c)은 2 이상이다. [QSV](https://github.com/obsproject/obs-studio/blob/33.0.3/plugins/obs-qsv11/obs-qsv11-LICENSE.txt)는 BSD-3-Clause 또는 GPLv2, [DeckLink](https://github.com/obsproject/obs-studio/blob/33.0.3/plugins/decklink/LICENSE.decklink-sdk)는 Boost, [RNNoise](https://github.com/obsproject/obs-studio/blob/33.0.3/plugins/obs-filters/rnnoise/COPYING)는 BSD 계열, [librtmp](https://github.com/obsproject/obs-studio/blob/33.0.3/plugins/obs-outputs/librtmp/COPYING)·[pthreads](https://github.com/obsproject/obs-studio/blob/33.0.3/deps/w32-pthreads/COPYING.LIB)는 LGPL이다. [Qt](https://www.qt.io/licensing/open-source-lgpl-obligations), [FFmpeg](https://ffmpeg.org/legal.html), [CEF](https://github.com/chromiumembedded/cef/blob/master/LICENSE.txt)는 실제 빌드별 라이선스·코덱 권리·하위 고지·라이브러리 교체와 디버깅 조건을 별도 대조한다. 상표 사용권이나 방송 콘텐츠의 권리는 따로 받아야 한다.
- **GPL/LGPL 인도** · 사내 실행만으로 공개 의무가 생긴다고 보지 않는다. 반면 설치한 PC를 넘기거나 설치본을 복제할 때에는 저작권·면책·라이선스, 배포한 실행물과 일치하는 전체 대응 소스 및 빌드 스크립트를 확보한다. [GPLv2 제3조](https://spdx.org/licenses/GPL-2.0-only.html)상 소스 동봉 또는 누구에게나 최소 3년 유효한 서면 제공 약정 등 적법한 경로가 필요하다. 상업 배포에서 제3자의 제안 전달 특례를 쓰지 않는다. [GPLv3 제6조](https://spdx.org/licenses/GPL-3.0-only.html), LGPL에 따른 소스·재링크와 필요한 설치 정보도 검토한다. 일반 홈페이지 링크 하나나 앱의 확인 체크만으로 이행되지 않는다. 상업 납품 전에는 제공할 자료와 이행 방법을 별도로 확인한다.
- **[이음오피스](https://ieumoffice.com/)** · [지정 릴리스](https://github.com/pblsketch/ieumoffice/releases/tag/v0.14.2)와 [NOTICE](https://github.com/pblsketch/ieumoffice/blob/v0.14.2/NOTICE) 및 [고지 생성 코드](https://github.com/pblsketch/ieumoffice/blob/v0.14.2/tools/gen-third-party-notices.mjs)를 확인했다. [Apache-2.0 제4·6조](https://www.apache.org/licenses/LICENSE-2.0)상 라이선스 사본, 적용되는 고지와 변경 표시를 보존하며 상표권은 별도다. Windows 배포본의 LICENSE.txt, NOTICE.txt, LICENSE-UNICODE.txt, THIRD-PARTY-NOTICES.txt, Electron·Chromium 고지, OFL 폰트, MIT·Apache 템플릿, PSF Python과 동반 라이브러리 조건을 유지한다. Android 전용 ML Kit 조건을 Windows에 적용하지 않았다. [고정 파일](../crates/win-adapter/src/office.rs)은 292,485,126바이트, SHA-256 `F5A19210D58F76B46543219B8F9FDC2943957B79ECD4998A829A297FD6E5A487`이다. 버전 조회는 로컬에서만 하며 별도 동의 후 대화형 설치와 등록 버전 재확인을 거친다. 이 값은 기존 코드의 검증 기준이다. 이번에 실행하거나 재설치하지 않았다.

독점 제품에 대해 공개소스 제공으로 재배포 제한이 해소된다고 추정하지 않는다. 별도의 재배포 계약을 받더라도 설치본과 포함된 오픈소스의 고지·소스 의무를 그 버전에 맞춰 다시 점검한다. 표는 공식 원문과 확인 가능한 구성물에 근거했다. 고객별 계약, 향후 변경되는 온라인 약관, 서드파티 설치본의 모든 파일과 부가 서비스, 제작자의 별도 허가 여부는 미확인이다.

## 다하고래 실행 파일의 고지

앱 정보에서 **다하고래 소스 라이선스 · MIT**, **오픈소스 및 글꼴 라이선스**, **Rust 표준 라이브러리 및 빌드 도구 고지**를 읽을 수 있습니다. 고지는 EXE에 들어 있으며 온라인 조회가 필요하지 않습니다. 제품별 약관 원문은 사용자가 해당 링크를 누를 때만 외부 브라우저에 표시됩니다.

### 감사 방법과 적용 범위

- [의존성 점검표](../verification/dependency-licenses.csv)는 이 빌드의 [Cargo.lock](../Cargo.lock) 외부 패키지 435개, [npm 잠금 파일](../ui/package-lock.json) 153개의 이름·버전·선언·용도·확인 수준을 담습니다. 패키지 목록은 실제로 링크된 함수나 배포되는 설치 파일의 목록과 다릅니다.
- **Rust** · 잠금 파일과 패키지 원본의 SHA-256을 435건 대조했습니다. Windows x64와 `custom-protocol` 기준 외부 266개 중 일반 의존 경로 251개와 나머지 빌드용 15개를 나눴습니다. 나머지 169개는 이 Windows 빌드의 의존 그래프 밖입니다. 이 중 139개는 압축 파일에서 고지 파일을 확인했고 30개는 매니페스트의 선언만 확인했습니다. 다른 운영체제로 배포하려면 재검토해야 합니다.
- **npm** · 153개 모두 npm 레지스트리의 해당 버전·무결성 필드·라이선스 선언을 잠금 파일과 대조했습니다. 로컬에 있는 98개의 선언도 확인했습니다. 화면 실행에 쓰이는 6개, 빌드 도구 2개, 타입 전용 2개, 개발·시험 88개입니다. 설치되지 않은 플랫폼 선택 패키지 55개는 레지스트리 기록만 확인했습니다. 로컬 개발 도구 `@rolldown/binding-win32-x64-msvc`, `@tauri-apps/cli-win32-x64-msvc`, `saxes`는 최상위 별도 고지 파일을 찾지 못해 메타데이터 확인으로 구분했습니다.
- **EXE의 고지 구성** · [앱 고지 258개](../assets/notices.json)는 Rust 일반 경로 251개, UI 실행 패키지 6개, WebView2 로더 1개입니다. [표준 라이브러리·도구 고지 18개](../assets/toolchain-notices.json)는 Rust 빌드용 15개, Rust 표준 라이브러리, Vite, Rolldown입니다. 다하고래의 [MIT 원문](../LICENSE)은 별도로 표시합니다. 고지가 들어 있다는 이유로 빌드 도구 전체가 배포 EXE에 들어간다고 해석하지 않습니다.

### 확인한 조건과 보완 사항

| 대상 | 확인한 라이선스와 처리 |
| --- | --- |
| 다하고래 | MIT, © 2026 Dahagorae. 소프트웨어의 사본이나 상당 부분을 배포할 때 저작권 표시와 허가문을 유지합니다. 외부 앱의 권리와 별개입니다. |
| Tauri 2.13.1 · muda 0.22.3 · windows 0.62.2 등 | MIT 또는 Apache-2.0 등 각 패키지의 허가문·저작권·면책 고지를 유지합니다. [배포 스크립트](../ui/scripts/release.mjs)가 Tauri와 muda의 주석·오류 메시지에서 저장소 주소를 생략하는 사실도 고지합니다. `regex-syntax`의 Unicode 표와 `tracing-core`의 spin 하위 고지를 추가했습니다. |
| 빠진 Rust 고지 | `alloc-stdlib`은 [해당 소스 커밋의 라이선스](https://raw.githubusercontent.com/dropbox/rust-alloc-no-stdlib/0a81fd6928ea3b33c8cd484aa4575d50ffb98012/LICENSE), `selectors`는 [MPL 전문](../ui/scripts/MPL-2.0.txt), `webview2-com`·`-sys`·`-macros`는 [Rust 바인딩의 MIT 원문](../ui/scripts/webview2-LICENSE.txt)을 보완했습니다. 이들 5개는 점검표에서 `bundled-upstream-notice`로 구분했습니다. |
| [MPL-2.0 제3.1~3.3조](https://www.mozilla.org/en-US/MPL/2.0/) | `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`의 수정하지 않은 해당 버전 원본 소스를 받을 수 있도록 각 항목에 정확한 .crate 주소와 라이선스를 넣었습니다. 5개 링크의 원본을 받아 잠금 파일의 해시와 대조했습니다. 재배포 시 원본에 계속 접근 가능한지 확인하고, 변경한 경우 해당 변경분도 포함해 제공해야 합니다. |
| [Microsoft.Web.WebView2 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) | Rust 바인딩과 별도로 MSVC x64 `WebView2LoaderStatic.lib`를 Microsoft 패키지와 대조했습니다. SHA-256은 `89C6B872783B8F6C3CEDBFF618ADB42082D455C615453AE10CFC753F1E8F25D8`입니다. [BSD-3-Clause](../ui/scripts/webview2-sdk-LICENSE.txt)와 [ANTLR 포함 원문 고지](../ui/scripts/webview2-sdk-NOTICE.txt)를 보존했습니다. [WebView2 Runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) 설치 파일은 내장하지 않습니다. |
| [Rust 표준 라이브러리](https://rust-lang.org/policies/licenses/) · MSVC | Rust 1.100.1의 `COPYRIGHT-library.html`, 구성 요소별 예외, Unicode·LLVM 관련 문구와 허가문을 포함했습니다. Visual Studio의 [빌드 도구 사용 자격](https://visualstudio.microsoft.com/license-terms/vs2026-ga-community/)과 [재배포 가능 코드](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution)는 제작·배포 환경별로 별도 확인해야 합니다. 이번 검사는 별도 계약의 유효성을 확인하지 않습니다. |
| React 및 도구 | React·React DOM 19.3.1, scheduler 0.28.0은 MIT, `@tauri-apps/api` 2.13.0은 MIT 또는 Apache-2.0입니다. 각 허가문 및 Vite 8.4.4와 Rolldown 1.5.1의 하위 고지를 포함했습니다. |
| [Pretendard 5.2.2 패키지](https://www.npmjs.com/package/@fontsource-variable/pretendard/v/5.2.2) | [저작권·예약 이름](https://github.com/orioncactus/pretendard/blob/main/LICENSE)과 [SIL OFL 1.1](https://openfontlicense.org/open-font-license-official-text/) 전문을 보존합니다. 글꼴 단독 판매는 금지되며 변경본의 예약 이름 제한과 OFL 유지 의무를 확인해야 합니다. Windows에서 참조하는 시스템 글꼴 파일은 재배포하지 않습니다. |
| 아이콘·이미지 | [Lucide React](https://github.com/lucide-icons/lucide/blob/main/LICENSE) 1.93.0의 ISC와 Feather 파생분의 MIT를 함께 고지합니다. 앱 목록은 일반 기능 아이콘을 사용합니다. 사용하지 않는 Iconify 브랜드 아이콘 개발 패키지를 의존성에서 뺐습니다. [고래 마크](../assets/icon.svg)와 [Windows 아이콘](../src-tauri/icons/)은 프로젝트에 있는 자산입니다. [고래 배경](../whale-bg.png)은 기존 기록상 생성형 AI로 제작됐습니다. 생성 서비스와 당시 약관, 원본 제작 증빙 및 상표 관련 권리까지 확인하지 못했습니다. |

검토한 Windows 실행 의존성의 공개 라이선스 선언에서 제품의 상업적 이용 자체를 일괄 금지하는 조건은 발견하지 못했습니다. 이 결과가 외부 프로그램 사전설치, 고객 PC 인도, 이미지·상표에 관한 포괄적인 허가를 뜻하지는 않습니다.

### 다시 확인할 때

잠금 파일, 대상 플랫폼, SDK, Rust 도구 또는 UI 자산을 바꾸면 [고지 생성기](../ui/scripts/notices.mjs)와 점검표를 함께 확인하세요. 필요한 패키지와 rust-docs가 이미 준비된 환경에서 `npm --prefix ui run notices -- --check`로 두 JSON의 일치 여부를 확인합니다. 라이선스 변경을 검토한 뒤 `npm --prefix ui run notices`로 갱신합니다. 빌드 시 외부 앱 설치 파일을 다운로드해 넣지 않습니다.
