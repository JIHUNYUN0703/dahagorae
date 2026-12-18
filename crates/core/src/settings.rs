use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Group {
    Extensions,
    Suggestions,
    Widgets,
    Search,
}

impl Group {
    pub const ALL: [Self; 4] = [
        Self::Extensions,
        Self::Suggestions,
        Self::Widgets,
        Self::Search,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Extensions => "파일 확장자 표시",
            Self::Suggestions => "시작 메뉴 추천·광고 끄기",
            Self::Widgets => "작업표시줄 위젯 숨기기",
            Self::Search => "작업표시줄 검색을 아이콘으로 축소",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Kind {
    #[serde(rename = "missing")]
    Missing,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "REG_DWORD")]
    Dword,
    #[serde(rename = "REG_SZ")]
    Text,
    // Read only so a mixed version-2 backup can discard its retired rows.
    #[serde(rename = "SPI", skip_serializing)]
    LegacySpi,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Value {
    pub kind: Kind,
    #[serde(deserialize_with = "required_nullable")]
    pub data: Option<String>,
}
fn required_nullable<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(d)
}

impl Value {
    pub fn unknown() -> Self {
        Self {
            kind: Kind::Unknown,
            data: None,
        }
    }
    pub fn missing() -> Self {
        Self {
            kind: Kind::Missing,
            data: None,
        }
    }
    pub fn dword(n: u32) -> Self {
        // The v0.2 backup contract uses a signed decimal Int32, even though
        // RegGetValueW and RegSetValueExW exchange the same 32 bits as a DWORD.
        Self {
            kind: Kind::Dword,
            data: Some((n as i32).to_string()),
        }
    }
    pub fn text(s: impl Into<String>) -> Self {
        Self {
            kind: Kind::Text,
            data: Some(s.into()),
        }
    }
    pub fn as_dword(&self) -> Option<u32> {
        if self.kind != Kind::Dword {
            return None;
        }
        let n = self.data.as_ref()?.parse::<i32>().ok()? as u32;
        (self == &Self::dword(n)).then_some(n)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Setting {
    pub group: Group,
    pub path: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    target: &'static str,
}
impl Setting {
    pub fn desired(&self) -> Value {
        Value {
            kind: self.kind,
            data: Some(self.target.to_owned()),
        }
    }
    pub fn location(&self) -> String {
        format!(r"HKCU\{}", self.path)
    }
    pub fn valid(&self, value: &Value) -> bool {
        match value.kind {
            Kind::Missing => value.data.is_none(),
            Kind::Dword => value.as_dword().is_some(),
            _ => false,
        }
    }
}

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const CONTENT: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";

const fn dword(
    group: Group,
    path: &'static str,
    name: &'static str,
    target: &'static str,
) -> Setting {
    Setting {
        group,
        path,
        name,
        kind: Kind::Dword,
        target,
    }
}

/// The only registry values the user process may change. All are HKCU DWORDs.
pub static SETTINGS: [Setting; 7] = [
    dword(Group::Extensions, ADVANCED, "HideFileExt", "0"),
    dword(
        Group::Suggestions,
        CONTENT,
        "SystemPaneSuggestionsEnabled",
        "0",
    ),
    dword(
        Group::Suggestions,
        CONTENT,
        "SubscribedContent-338388Enabled",
        "0",
    ),
    dword(
        Group::Suggestions,
        CONTENT,
        "SubscribedContent-338389Enabled",
        "0",
    ),
    dword(Group::Suggestions, CONTENT, "SoftLandingEnabled", "0"),
    dword(Group::Widgets, ADVANCED, "TaskbarDa", "0"),
    dword(
        Group::Search,
        r"Software\Microsoft\Windows\CurrentVersion\Search",
        "SearchboxTaskbarMode",
        "1",
    ),
];

pub fn find(id: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|s| s.name == id)
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot(pub BTreeMap<&'static str, Value>);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: &'static str,
    pub path: String,
    pub current: Value,
    pub target: Value,
    pub kind: Kind,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: Group,
    pub title: &'static str,
    pub selected: bool,
    pub readable: bool,
    pub changes: usize,
    pub values: Vec<Entry>,
}

impl Snapshot {
    pub fn get(&self, s: &Setting) -> Value {
        self.0
            .get(s.name)
            .filter(|v| s.valid(v))
            .cloned()
            .unwrap_or_else(Value::unknown)
    }
    pub fn presets(&self) -> Vec<Preset> {
        Group::ALL
            .into_iter()
            .map(|id| {
                let values: Vec<_> = SETTINGS
                    .iter()
                    .filter(|s| s.group == id)
                    .map(|s| Entry {
                        name: s.name,
                        path: s.location(),
                        current: self.get(s),
                        target: s.desired(),
                        kind: s.kind,
                    })
                    .collect();
                let readable = values.iter().all(|e| e.current.kind != Kind::Unknown);
                let changes = if readable {
                    values.iter().filter(|e| e.current != e.target).count()
                } else {
                    0
                };
                Preset {
                    id,
                    title: id.title(),
                    selected: readable,
                    readable,
                    changes,
                    values,
                }
            })
            .collect()
    }
}
