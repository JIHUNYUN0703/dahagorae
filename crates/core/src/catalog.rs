//! Immutable for the lifetime of a session. Only the adapter reads files.
//! A custom row can add a WinGet ID, never a command, URL or quick selection.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    ops::Deref,
    sync::{Arc, LazyLock},
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Winget,
    Direct,
    IeumOffice,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    Standard,
    Expert,
    Office,
    Custom,
}

#[derive(Debug, Clone, Serialize)]
pub struct App {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub source: Source,
    pub section: Section,
    #[serde(rename = "excludeFromSelectAll")]
    pub exclude_from_select_all: bool,
    pub packs: &'static [&'static str],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternate: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installer: Option<&'static str>,
    #[serde(rename = "targetVersion", skip_serializing_if = "Option::is_none")]
    pub target_version: Option<&'static str>,
}

fn standard(
    id: &str,
    name: &str,
    category: &str,
    description: &str,
    packs: &'static [&'static str],
) -> App {
    App {
        id: id.into(),
        name: name.into(),
        category: category.into(),
        description: description.into(),
        source: Source::Winget,
        section: Section::Standard,
        exclude_from_select_all: false,
        packs,
        alternate: None,
        installer: None,
        target_version: None,
    }
}

pub const WHALE_ID: &str = "NAVER.Whale";
pub const OFFICE_ID: &str = "ieumoffice";
pub const OFFICE_VERSION: &str = "0.14.2";
pub const OFFICE_FILE: &str = "IeumOffice-Setup-0.14.2.exe";
pub const MAX_CUSTOM_BYTES: usize = 128 * 1024;

#[derive(Debug, Clone)]
pub struct Catalog(Arc<[App]>);

impl Deref for Catalog {
    type Target = [App];
    fn deref(&self) -> &[App] {
        &self.0
    }
}

pub static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog(Arc::from([
        standard(
            "Bandisoft.Bandizip",
            "반디집",
            "파일·문서",
            "압축 및 압축 해제",
            &["기본"],
        ),
        standard(
            "Kakao.KakaoTalk",
            "카카오톡",
            "인터넷",
            "PC 메신저",
            &["기본"],
        ),
        standard(
            "Bandisoft.BandiView",
            "반디뷰",
            "미디어",
            "이미지 뷰어",
            &["기본"],
        ),
        standard(WHALE_ID, "네이버 웨일", "인터넷", "웹 브라우저", &["기본"]),
        standard(
            "Discord.Discord",
            "Discord",
            "게임",
            "음성·텍스트 채팅",
            &["기본"],
        ),
        standard("Valve.Steam", "Steam", "게임", "게임 라이브러리", &["기본"]),
        standard(
            "CPUID.CPU-Z",
            "CPU-Z",
            "PC 점검",
            "CPU·메모리 정보",
            &["점검"],
        ),
        standard(
            "TechPowerUp.GPU-Z",
            "GPU-Z",
            "PC 점검",
            "그래픽 카드 정보",
            &["점검"],
        ),
        standard(
            "CPUID.HWMonitor",
            "HWMonitor Free",
            "PC 점검",
            "온도·전압·팬 속도 확인",
            &["점검"],
        ),
        standard(
            "CrystalDewWorld.CrystalDiskInfo",
            "CrystalDiskInfo",
            "PC 점검",
            "저장장치 상태 확인",
            &["점검"],
        ),
        standard(
            "CrystalDewWorld.CrystalDiskMark",
            "CrystalDiskMark",
            "PC 점검",
            "저장장치 성능 측정",
            &["점검"],
        ),
        App {
            exclude_from_select_all: true,
            ..standard("Git.Git", "Git", "파일·문서", "버전 관리 · 개별 선택", &[])
        },
        App {
            source: Source::IeumOffice,
            section: Section::Office,
            exclude_from_select_all: true,
            installer: Some(OFFICE_FILE),
            target_version: Some(OFFICE_VERSION),
            ..standard(
                OFFICE_ID,
                "이음오피스",
                "문서/오피스",
                &format!("한글·PDF 편집 · 지정 {OFFICE_VERSION}"),
                &[],
            )
        },
        App {
            source: Source::Direct,
            section: Section::Expert,
            exclude_from_select_all: true,
            ..standard(
                "procexp",
                "Process Explorer",
                "PC 점검",
                "프로세스 분석 · 포터블",
                &[],
            )
        },
        App {
            source: Source::Direct,
            section: Section::Expert,
            exclude_from_select_all: true,
            ..standard(
                "autoruns",
                "Autoruns",
                "PC 점검",
                "시작 프로그램 점검 · 포터블",
                &[],
            )
        },
        App {
            section: Section::Expert,
            exclude_from_select_all: true,
            ..standard(
                "OBSProject.OBSStudio",
                "OBS Studio",
                "미디어",
                "화면 녹화 및 방송 · 개별 선택",
                &[],
            )
        },
    ]))
});

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Extension {
    Rows(Vec<CustomApp>),
    Object { apps: Vec<CustomApp> },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CustomApp {
    #[serde(alias = "wingetId")]
    id: String,
    name: Option<String>,
    category: Option<String>,
    description: Option<String>,
    source: Option<String>,
}

fn valid_id(id: &str) -> bool {
    id.len() <= 128
        && id.contains('.')
        && id.split('.').all(|part| {
            part.starts_with(|c: char| c.is_ascii_alphanumeric())
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_+".contains(&b))
        })
}

fn label(s: &str, limit: usize) -> bool {
    !s.trim().is_empty() && s.chars().count() <= limit && !s.chars().any(|c| {
        c.is_control() || matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
    })
}

impl Catalog {
    pub fn lookup(&self, id: &str) -> Option<&App> {
        self.iter().find(|a| a.id == id)
    }
    pub fn select(&self, ids: &[String]) -> Result<Vec<App>, &'static str> {
        if ids.is_empty() || ids.len() > self.len() {
            return Err("유틸리티를 선택하세요.");
        }
        let mut seen = BTreeSet::new();
        ids.iter()
            .filter(|id| seen.insert(*id))
            .map(|id| {
                self.lookup(id)
                    .cloned()
                    .ok_or("목록에 없는 유틸리티입니다.")
            })
            .collect()
    }

    /// Merge atomically. Built-in rows always win and repeated IDs are ignored.
    pub fn merged(&self, bytes: &[u8]) -> Result<Catalog, &'static str> {
        if bytes.len() > MAX_CUSTOM_BYTES {
            return Err("추가 목록이 128 KiB를 초과합니다.");
        }
        let input = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let (Extension::Rows(rows) | Extension::Object { apps: rows }) =
            serde_json::from_slice(input).map_err(|_| "추가 목록의 JSON 형식을 확인하세요.")?;
        if rows.len() > 64 {
            return Err("추가 앱은 최대 64개까지 지원합니다.");
        }
        let mut items = self.to_vec();
        for row in rows {
            let id = row.id.as_str();
            if items.iter().any(|app| app.id.eq_ignore_ascii_case(id)) {
                continue;
            }
            if !valid_id(id)
                || row
                    .source
                    .is_some_and(|s| !s.eq_ignore_ascii_case("winget"))
            {
                return Err("추가 앱에는 정확한 WinGet 패키지 ID만 사용할 수 있습니다.");
            }
            let name = row.name.as_deref().unwrap_or(id);
            let category = row.category.as_deref().unwrap_or("사용자 추가");
            let description = row.description.as_deref().unwrap_or(id);
            if !label(name, 128)
                || !label(category, 24)
                || !label(description, 128)
                || items
                    .iter()
                    .any(|a| a.name.eq_ignore_ascii_case(name.trim()))
            {
                return Err("추가 앱의 이름이 중복되거나 표시 문구가 올바르지 않습니다.");
            }
            items.push(App {
                section: Section::Custom,
                exclude_from_select_all: true,
                alternate: id
                    .eq_ignore_ascii_case("Google.Chrome")
                    .then_some("Google.Chrome.EXE"),
                ..standard(id, name.trim(), category.trim(), description.trim(), &[])
            });
        }
        Ok(Catalog(items.into()))
    }
}

pub fn lookup(id: &str) -> Option<&'static App> {
    CATALOG.lookup(id)
}
