use crate::hardware::{Feed, Inventory, Reading, Row, decimal};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    Good,
    Review,
    Warning,
    Info,
    Unknown,
}
use Level::*;

impl Level {
    pub const ALL: [Self; 5] = [Good, Review, Warning, Info, Unknown];
    pub fn label(self) -> &'static str {
        match self {
            Good => "정상",
            Review => "확인 권장",
            Warning => "경고",
            Info => "안내",
            Unknown => "미확인",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub title: &'static str,
    pub level: Level,
    pub detail: String,
    pub source: &'static str,
    pub link: Option<&'static str>,
    // Only explicitly projected settings can contribute details to the card.
    #[serde(skip)]
    card_detail: Option<String>,
}

impl Check {
    pub(crate) fn card_caption(&self) -> String {
        match &self.card_detail {
            Some(text) => format!("{} · {text}", self.title),
            None => self.title.into(),
        }
    }
}

fn describe(mut lines: Vec<String>, partial: bool) -> String {
    if partial {
        lines.push(if lines.is_empty() {
            "미확인".into()
        } else {
            "일부 정보 미확인".into()
        });
    }
    lines.join(" · ")
}
fn verdict(alert: bool, partial: bool) -> Level {
    if alert {
        Review
    } else if partial {
        Unknown
    } else {
        Good
    }
}

pub fn evaluate(inv: &Inventory) -> Vec<Check> {
    use Feed::*;
    vec![
        clock(inv.get(Modules)),
        modules(inv.get(Modules)),
        drivers(inv.get(Devices)),
        refresh(inv.get(Displays)),
        layout(inv.get(Layout)),
        space(inv.get(Space)),
        boot(inv.get(SecureBoot)),
    ]
}

fn clock(data: &Reading) -> Check {
    let mut partial = data.incomplete();
    let mut low = false;
    let mut lines = vec![];
    for module in &data.rows {
        let (label, threshold) = match module.num("SMBIOSMemoryType") {
            Some(26) => ("DDR4", Some(2666)),
            Some(34) => ("DDR5", Some(4800)),
            _ => ("규격 미확인", None),
        };
        let speed = module.speed();
        match (speed, threshold) {
            (Some(n), Some(limit)) => low |= n <= limit,
            _ => partial = true,
        }
        let note = format!(
            "{label} {}",
            speed.map_or("설정 속도 미확인".into(), |n| format!("{n} MHz"))
        );
        if !lines.contains(&note) {
            lines.push(note);
        }
    }
    if low {
        lines.push("XMP/EXPO 설정을 확인하세요.".into());
    }
    let detail = describe(lines, partial);
    Check {
        title: "메모리 클럭",
        card_detail: low.then(|| detail.clone()),
        level: verdict(low, partial),
        detail,
        source: "Win32_PhysicalMemory.SMBIOSMemoryType / ConfiguredClockSpeed",
        link: None,
    }
}

fn modules(data: &Reading) -> Check {
    let count = data.rows.len();
    let sizes: BTreeSet<_> = data
        .rows
        .iter()
        .filter_map(|r| r.positive("Capacity"))
        .collect();
    let rates: BTreeSet<_> = data.rows.iter().filter_map(Row::speed).collect();
    let missing_capacity = data.rows.iter().any(|r| r.positive("Capacity").is_none());
    let missing_speed = data.rows.iter().any(|r| r.speed().is_none());
    let partial = data.incomplete() || missing_capacity || missing_speed;
    let odd = !data.incomplete() && count > 1 && !count.is_multiple_of(2);
    let mismatch = sizes.len() > 1 || rates.len() > 1;
    let mut notes = vec![match count {
        0 => "모듈 수 미확인".into(),
        n if data.incomplete() => format!("조회된 모듈 {n}개 · 전체 수 미확인"),
        n => format!("모듈 {n}개"),
    }];
    // Only compare known values. An unavailable speed cannot erase a measured
    // capacity difference, or vice versa. A partial list never proves a match.
    if mismatch {
        notes.push(
            match (sizes.len() > 1, rates.len() > 1) {
                (true, true) => "용량·설정 속도 불일치",
                (true, false) => "용량 불일치",
                _ => "설정 속도 불일치",
            }
            .into(),
        );
    } else if !partial {
        notes.push(
            match count {
                1 => "모듈 구성을 확인하세요.",
                _ if odd => "용량·설정 속도 일치",
                _ => "모듈 구성 일치 (용량·설정 속도)",
            }
            .into(),
        );
    }
    if missing_capacity {
        notes.push("일부 용량 미확인".into());
    }
    if missing_speed {
        notes.push("일부 설정 속도 미확인".into());
    }
    if odd {
        notes.push("구성 및 채널 모드를 확인하세요.".into());
    }
    let detail = notes.join(" · ");
    let level = if partial {
        Unknown
    } else if count == 1 || odd || mismatch {
        Review
    } else {
        Good
    };
    Check {
        title: "메모리 모듈 구성",
        card_detail: Some(detail.clone()),
        level,
        detail,
        source: "Win32_PhysicalMemory 모듈 수 / Capacity / ConfiguredClockSpeed",
        link: None,
    }
}

pub fn problem(code: Option<u64>) -> bool {
    matches!(code,Some(n) if n != 0 && n != 22 && n < u32::MAX as u64)
}

fn drivers(data: &Reading) -> Check {
    let mut partial = data.incomplete();
    let mut warning = false;
    let mut codes = BTreeSet::new();
    let mut disabled = 0;
    let mut lines = vec![];
    for row in &data.rows {
        match row.num("ConfigManagerErrorCode") {
            Some(0) => (),
            Some(22) => disabled += 1,
            Some(n) if problem(Some(n)) => {
                codes.insert(n);
                let name = row.text("Name").unwrap_or_else(|| "장치명 미확인".into());
                let detail = match n {
                    28 => " · 드라이버 미설치",
                    43 => " · 장치 오류",
                    _ => "",
                };
                warning |= matches!(n, 28 | 43);
                lines.push(format!("{name} (코드 {n}{detail})"));
            }
            _ => partial = true,
        }
    }
    let level = if warning {
        Warning
    } else {
        verdict(!lines.is_empty(), partial)
    };
    if level == Good {
        lines.push("문제 장치 없음".into());
    }
    if disabled > 0 {
        lines.push(format!("수동 비활성화 {disabled}개 제외"));
    }
    // The local detail can contain a device or account name. Only forward
    // the documented error categories here, never the provider's strings.
    let mut safe = vec![];
    if codes.remove(&28) {
        safe.push("드라이버 미설치 (코드 28)".into());
    }
    if codes.remove(&43) {
        safe.push("장치 오류 (코드 43)".into());
    }
    if !codes.is_empty() {
        safe.push("기타 장치 오류".into());
    }
    Check {
        title: "장치 드라이버 상태",
        card_detail: (!safe.is_empty()).then(|| describe(safe, partial)),
        level,
        detail: describe(lines, partial),
        source: "Win32_PnPEntity.ConfigManagerErrorCode / Name",
        link: Some("devices"),
    }
}

pub fn max_refresh(
    width: u32,
    height: u32,
    modes: impl IntoIterator<Item = (u32, u32, u32)>,
) -> Option<u32> {
    modes
        .into_iter()
        .filter(|&(w, h, hz)| width == w && height == h && hz > 1 && hz != u32::MAX)
        .map(|m| m.2)
        .max()
}

fn refresh(data: &Reading) -> Check {
    let mut partial = data.incomplete();
    let mut lower = vec![];
    let mut lines = vec![];
    for (i, row) in data.rows.iter().enumerate() {
        let valid = |key| row.positive(key).filter(|&v| v < u32::MAX as u64);
        let resolution = valid("Width").zip(valid("Height"));
        let now = valid("Current").filter(|&v| v > 1);
        let max = valid("Maximum")
            .filter(|&v| resolution.is_some() && v > 1 && now.is_none_or(|n| n <= v));
        let hz = |s: Option<u64>| s.map_or("미확인".into(), |n| format!("{n} Hz"));
        let name = if data.rows.len() > 1 {
            format!("화면 {} · ", i + 1)
        } else {
            String::new()
        };
        let res = resolution.map_or("해상도 미확인".into(), |(w, h)| format!("{w}×{h}"));
        let line = format!("{name}{res} · 현재 {} / 최대 {}", hz(now), hz(max));
        match now.zip(max) {
            Some((a, b)) if a < b => lower.push(line.clone()),
            None => partial = true,
            _ => {}
        }
        lines.push(line);
    }
    Check {
        title: "모니터 주사율",
        level: verdict(!lower.is_empty(), partial),
        card_detail: (!lower.is_empty()).then(|| describe(lower, partial)),
        detail: describe(lines, partial),
        source: "EnumDisplaySettingsW · 현재 모드 / 동일 해상도 지원 모드",
        link: Some("display"),
    }
}

fn layout(data: &Reading) -> Check {
    const TEN_GB: u64 = 10_000_000_000;
    let mut partial = data.incomplete();
    let mut raw = false;
    let mut unallocated = false;
    let mut lines = vec![];
    for row in &data.rows {
        let name = row
            .num("Number")
            .filter(|&n| n < u32::MAX as u64)
            .map_or("디스크 번호 미확인".into(), |n| {
                format!("디스크 {n}")
            });
        let style = match row.num("PartitionStyle") {
            Some(0) => {
                raw = true;
                "RAW 미초기화"
            }
            Some(1) => "MBR",
            Some(2) => "GPT",
            _ => {
                partial = true;
                "파티션 형식 미확인"
            }
        };
        let extent = match row.num("LargestFreeExtent") {
            None => {
                partial = true;
                "미확인".to_owned()
            }
            Some(n) if n < 10_000_000 => crate::hardware::bytes(n, false),
            Some(n) if (TEN_GB - 5_000_000..TEN_GB).contains(&n) => "10 GB 미만".into(),
            Some(n) => {
                unallocated |= n >= TEN_GB;
                format!("{} GB", decimal(n as f64 / 1e9))
            }
        };
        lines.push(format!("{name} · {style} · 최대 연속 미할당 {extent}"));
    }
    let mut safe = vec![];
    if raw {
        safe.push("RAW 미초기화".into());
    }
    if unallocated {
        safe.push("연속 미할당 공간 10 GB 이상".into());
    }
    Check {
        title: "미할당 디스크",
        card_detail: (!safe.is_empty()).then(|| describe(safe, partial)),
        level: if raw || unallocated {
            Warning
        } else {
            verdict(false, partial)
        },
        detail: describe(lines, partial),
        source: r"ROOT\Microsoft\Windows\Storage · MSFT_Disk.Number / PartitionStyle / LargestFreeExtent",
        link: Some("disk"),
    }
}
fn space(data: &Reading) -> Check {
    let pair = data
        .single()
        .filter(|_| data.issue.is_none())
        .and_then(|r| r.num("FreeSpace").zip(r.positive("Size")))
        .filter(|(f, s)| f <= s);
    let (level, detail) = match pair {
        None => (Unknown, "C: 용량 미확인".into()),
        Some((free, size)) => {
            let low = (free as u128) * 5 < size as u128;
            let pct = free as f64 * 100. / size as f64;
            let percent = if low && pct >= 19.95 {
                "20% 미만".into()
            } else {
                format!("{}%", decimal((pct * 10.).round() / 10.))
            };
            (
                verdict(low, false),
                format!(
                    "C: {percent} 남음 · {} GB 사용 가능",
                    decimal(free as f64 / 1e9)
                ),
            )
        }
    };
    Check {
        title: "시스템 드라이브 여유",
        card_detail: (level == Review).then(|| "남은 공간 20% 미만".into()),
        level,
        detail,
        source: "Win32_LogicalDisk (C:) · FreeSpace / Size",
        link: None,
    }
}
fn boot(data: &Reading) -> Check {
    let (level, detail) = match data
        .single()
        .filter(|_| data.issue.is_none())
        .and_then(|r| r.num("UEFISecureBootEnabled"))
    {
        Some(1) => (Good, "활성"),
        Some(0) => (Info, "비활성"),
        _ => (Unknown, "미확인"),
    };
    Check {
        title: "Secure Boot",
        card_detail: (level == Info).then(|| "비활성".into()),
        level,
        detail: detail.into(),
        source: r"HKLM\SYSTEM\CurrentControlSet\Control\SecureBoot\State\UEFISecureBootEnabled",
        link: None,
    }
}
