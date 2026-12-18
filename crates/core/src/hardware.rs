use crate::{
    privacy::model,
    quality::{self, Check},
};
use serde::Serialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feed {
    Cpu,
    Dxgi,
    Video,
    Installed,
    Modules,
    Storage,
    Drives,
    Board,
    Bios,
    Devices,
    Displays,
    Layout,
    Space,
    SecureBoot,
    OperatingSystem,
}

impl Feed {
    pub const ALL: [Self; 15] = [
        Self::Cpu,
        Self::Dxgi,
        Self::Video,
        Self::Installed,
        Self::Modules,
        Self::Storage,
        Self::Drives,
        Self::Board,
        Self::Bios,
        Self::Devices,
        Self::Displays,
        Self::Layout,
        Self::Space,
        Self::SecureBoot,
        Self::OperatingSystem,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Dxgi => "DXGI · DXCore",
            Self::Video => "그래픽 장치",
            Self::Installed => "설치 메모리",
            Self::Modules => "메모리 모듈",
            Self::Storage => "물리 디스크",
            Self::Drives => "디스크 드라이브",
            Self::Board => "메인보드",
            Self::Bios => "BIOS",
            Self::Devices => "장치 드라이버",
            Self::Displays => "모니터",
            Self::Layout => "디스크 파티션",
            Self::Space => "C 드라이브",
            Self::SecureBoot => "Secure Boot",
            Self::OperatingSystem => "Windows 버전",
        }
    }
}

pub trait HardwarePort: Send + Sync {
    fn read(&self, feed: Feed) -> Reading;
}

/// A projection of provider data. No arbitrary WMI properties cross the port.
#[derive(Debug, Clone, Default)]
pub struct Row(BTreeMap<&'static str, String>);

impl Row {
    pub fn with(mut self, field: &'static str, value: impl ToString) -> Self {
        self.set(field, value);
        self
    }
    pub fn set(&mut self, field: &'static str, value: impl ToString) {
        self.0.insert(field, value.to_string());
    }
    pub fn text(&self, field: &str) -> Option<String> {
        model(self.0.get(field)?)
    }
    pub fn num(&self, field: &str) -> Option<u64> {
        self.0.get(field)?.parse().ok().filter(|n| *n != u64::MAX)
    }
    pub fn positive(&self, field: &str) -> Option<u64> {
        self.num(field).filter(|&n| n > 0)
    }
    pub fn speed(&self) -> Option<u64> {
        self.positive("ConfiguredClockSpeed").filter(|&n| n < 65535)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Reading {
    pub rows: Vec<Row>,
    pub issue: Option<&'static str>,
}
impl Reading {
    pub fn one(row: Row) -> Self {
        Self {
            rows: vec![row],
            issue: None,
        }
    }
    pub fn failed(reason: &'static str) -> Self {
        Self {
            rows: vec![],
            issue: Some(reason),
        }
    }
    pub fn single(&self) -> Option<&Row> {
        if let [one] = &self.rows[..] {
            Some(one)
        } else {
            None
        }
    }
    pub fn incomplete(&self) -> bool {
        self.rows.is_empty() || self.issue.is_some()
    }
    fn entries(&self) -> impl Iterator<Item = Row> + '_ {
        self.rows
            .iter()
            .cloned()
            .chain(self.rows.is_empty().then(Row::default))
    }
}

#[derive(Debug, Default, Clone)]
pub struct Inventory(BTreeMap<Feed, Reading>);
impl Inventory {
    pub fn set(&mut self, feed: Feed, read: Reading) {
        self.0.insert(feed, read);
    }
    pub fn get(&self, feed: Feed) -> &Reading {
        static EMPTY: LazyLock<Reading> = LazyLock::new(|| Reading::failed("미확인"));
        self.0.get(&feed).unwrap_or(&EMPTY)
    }
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PartKind {
    Cpu,
    Gpu,
    Ram,
    Disk,
    Board,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fact {
    pub label: String,
    pub value: Option<String>,
    pub source: String,
    pub bytes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub kind: PartKind,
    pub title: String,
    pub facts: Vec<Fact>,
    pub note: Option<String>,
    pub integrated: Option<bool>,
    pub kind_source: Option<&'static str>,
}

fn numbered(name: &str, index: usize, count: usize) -> String {
    if count <= 1 {
        name.to_string()
    } else {
        format!("{name} {}", index + 1)
    }
}

pub fn decimal(value: f64) -> String {
    format!("{value:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

pub fn bytes(size: u64, disk: bool) -> String {
    let amount = size as f64;
    let gib = decimal(amount / 1_073_741_824.);
    if disk && size >= 1_000_000_000 {
        format!("{} GB · {gib} GiB", decimal(amount / 1e9))
    } else if size >= 1 << 30 {
        format!("{gib} GiB")
    } else if size >= 1 << 20 {
        format!("{} MiB", decimal(amount / 1_048_576.))
    } else if size >= 1024 {
        format!("{} KiB", decimal(amount / 1024.))
    } else {
        format!("{size} B")
    }
}

impl Part {
    fn new(kind: PartKind, title: String) -> Self {
        Self {
            kind,
            title,
            facts: vec![],
            note: None,
            integrated: None,
            kind_source: None,
        }
    }
    fn add(&mut self, label: impl Into<String>, value: Option<String>, source: impl Into<String>) {
        self.facts.push(Fact {
            label: label.into(),
            value,
            source: source.into(),
            bytes: None,
        });
    }
    fn capacity(&mut self, label: impl Into<String>, size: Option<u64>, source: impl Into<String>) {
        let value = size.map(|v| bytes(v, self.kind == PartKind::Disk));
        self.facts.push(Fact {
            label: label.into(),
            value,
            source: source.into(),
            bytes: size.map(|n| n.to_string()),
        });
    }
}

fn cpus(out: &mut Vec<Part>, data: &Reading) {
    for (i, row) in data.entries().enumerate() {
        let mut p = Part::new(PartKind::Cpu, numbered("CPU", i, data.rows.len()));
        let name = row.text("Name");
        let fallback = row.text("ProcessorNameString");
        let source = if name.is_none() && fallback.is_some() {
            "레지스트리 · ProcessorNameString"
        } else {
            "Win32_Processor.Name"
        };
        p.add("모델명", name.or(fallback), source);
        for (label, key, substitute, api) in [
            (
                "물리 코어",
                "NumberOfCores",
                "ActiveCores",
                "GetLogicalProcessorInformationEx",
            ),
            (
                "논리 프로세서",
                "NumberOfLogicalProcessors",
                "ActiveThreads",
                "GetActiveProcessorCount",
            ),
        ] {
            let primary = row.positive(key).filter(|&n| n < u32::MAX as u64);
            let extra = row.positive(substitute).filter(|&n| n < u32::MAX as u64);
            let source = if primary.is_none() && extra.is_some() {
                api.to_owned()
            } else {
                format!("Win32_Processor.{key}")
            };
            p.add(label, primary.or(extra).map(|n| format!("{n}개")), source);
        }
        p.note = data.issue.map(str::to_string);
        out.push(p);
    }
}

fn display_only(name: &str) -> bool {
    let s = name
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    [
        "basic render driver",
        "기본 렌더 드라이버",
        "remote display",
        "원격 디스플레이",
        "virtual display",
        "가상 디스플레이",
        "indirect display",
        "mirror driver",
        "rdpudd",
        "software adapter",
    ]
    .iter()
    .any(|t| s.contains(t))
}

fn gpu_name(s: &str) -> String {
    s.split_whitespace()
        .collect::<String>()
        .to_ascii_uppercase()
}

// The report and driver lookup must agree on what counts as a device.
// Keep unknown rows, but exclude remote, software and display-only adapters.
pub(crate) fn dxgi_gpus(data: &Reading) -> impl Iterator<Item = &Row> {
    data.rows.iter().filter(|row| {
        row.num("Flags").unwrap_or(0) & 3 == 0
            && row.num("AdapterType").unwrap_or(0) & ((1 << 2) | (1 << 6)) == 0
            && !display_only(&row.text("Name").unwrap_or_default())
    })
}

pub(crate) fn video_gpus(data: &Reading) -> impl Iterator<Item = &Row> {
    data.rows
        .iter()
        .filter(|row| !display_only(&row.text("Name").unwrap_or_default()))
}

pub(crate) fn graphics(out: &mut Vec<Part>, dxgi: &Reading, wmi: &Reading) {
    let mut devices = vec![];
    let mut unmatched = vec![];
    for row in dxgi_gpus(dxgi) {
        devices.push((row, true));
        unmatched.push(gpu_name(&row.text("Name").unwrap_or_default()));
    }
    for row in video_gpus(wmi) {
        let Some(name) = row.text("Name") else {
            continue;
        };
        // Match occurrences, preserving two cards of the very same model.
        if let Some(index) = unmatched.iter().position(|n| n == &gpu_name(&name)) {
            unmatched.swap_remove(index);
        } else {
            devices.push((row, false));
        }
    }
    let empty = Row::default();
    if devices.is_empty() {
        devices.push((&empty, false));
    }
    for (i, &(row, native)) in devices.iter().enumerate() {
        let mut p = Part::new(PartKind::Gpu, numbered("GPU", i, devices.len()));
        let name = row.text("Name").filter(|s| {
            !s.to_ascii_lowercase().contains("basic display adapter")
                && !s.contains("기본 디스플레이 어댑터")
        });
        let mut vram = None;
        if native && name.is_some() {
            vram = row
                .positive("DedicatedVideoMemory")
                .filter(|&n| n != u32::MAX as u64);
            (p.integrated, p.kind_source) = match row.num("Integrated") {
                Some(n @ 0..=1) => (Some(n == 1), Some("DXCore · IsIntegrated")),
                _ => match row.num("AdapterType").unwrap_or(0) & 48 {
                    16 => (Some(false), Some("WDDM · HybridDiscrete")),
                    32 => (Some(true), Some("WDDM · HybridIntegrated")),
                    _ => (None, None),
                },
            };
        }
        if name.is_none() {
            p.note = Some("그래픽 장치 모델을 확인하지 못했습니다.".into());
        }
        p.add(
            "모델명",
            name,
            if native {
                "DXGI · Description"
            } else {
                "Win32_VideoController.Name"
            },
        );
        p.capacity("전용 VRAM", vram, "DXGI · DedicatedVideoMemory");
        out.push(p);
    }
}

fn memory(out: &mut Vec<Part>, installed: &Reading, modules: &Reading) {
    let mut p = Part::new(PartKind::Ram, "메모리".into());
    let total = installed.single().and_then(|r| r.positive("Bytes"));
    let sum = if modules.incomplete() {
        None
    } else {
        modules
            .rows
            .iter()
            .try_fold(0u64, |sum, row| sum.checked_add(row.positive("Capacity")?))
    };
    let source = match (total, sum) {
        (Some(n), Some(m)) if n != m => {
            p.note = Some(format!(
                "설치 용량과 모듈 합계({})가 다릅니다.",
                bytes(m, false)
            ));
            "GetPhysicallyInstalledSystemMemory"
        }
        (Some(_), _) => "GetPhysicallyInstalledSystemMemory",
        (None, Some(_)) => "Win32_PhysicalMemory.Capacity 합계",
        _ => "GetPhysicallyInstalledSystemMemory / 모듈 합계",
    };
    p.capacity("설치된 RAM", total.or(sum), source);
    for (i, row) in modules.entries().enumerate() {
        let prefix = if modules.rows.is_empty() {
            "모듈".into()
        } else {
            format!("모듈 {}", i + 1)
        };
        p.capacity(
            format!("{prefix} 용량"),
            row.positive("Capacity"),
            "Win32_PhysicalMemory.Capacity",
        );
        p.add(
            format!("{prefix} 설정 속도"),
            row.speed().map(|n| format!("{n} MHz (WMI)")),
            "Win32_PhysicalMemory.ConfiguredClockSpeed",
        );
    }
    out.push(p);
}

fn disks(out: &mut Vec<Part>, storage: &Reading, drives: &Reading) {
    // Provider indexes cannot be joined safely. Choose one whole inventory.
    let native = !storage.rows.is_empty() && (storage.issue.is_none() || drives.incomplete());
    let (data, source) = if native {
        (storage, "MSFT_PhysicalDisk")
    } else {
        (drives, "Win32_DiskDrive")
    };
    for (i, row) in data.entries().enumerate() {
        let mut p = Part::new(PartKind::Disk, numbered("물리 디스크", i, data.rows.len()));
        p.add("모델명", row.text("Model"), format!("{source}.Model"));
        p.capacity("전체 용량", row.positive("Size"), format!("{source}.Size"));
        let media = match (native, row.num("MediaType")) {
            (true, Some(3)) => Some("HDD".into()),
            (true, Some(4)) => Some("SSD".into()),
            _ => None,
        };
        p.add("저장 방식", media, "MSFT_PhysicalDisk.MediaType");
        p.note = data.issue.map(str::to_string);
        out.push(p);
    }
}

fn motherboard(out: &mut Vec<Part>, board: &Reading, bios: &Reading) {
    let mut p = Part::new(PartKind::Board, "메인보드".into());
    for (data, label, key, extra, source) in [
        (
            board,
            "보드 모델",
            "Product",
            "BaseBoardProduct",
            "Win32_BaseBoard.Product",
        ),
        (
            bios,
            "BIOS 버전",
            "SMBIOSBIOSVersion",
            "BIOSVersion",
            "Win32_BIOS.SMBIOSBIOSVersion",
        ),
    ] {
        for (i, row) in data.entries().enumerate() {
            let primary = row.text(key);
            let alt = row.text(extra);
            let from = if primary.is_none() && alt.is_some() {
                format!("레지스트리 · {extra}")
            } else {
                source.into()
            };
            p.add(numbered(label, i, data.rows.len()), primary.or(alt), from);
        }
    }
    out.push(p);
}

#[derive(Debug, Clone, Serialize)]
pub struct Profile {
    pub ryzen: bool,
}

impl Profile {
    pub fn detect(hardware: &[Part]) -> Self {
        Self {
            ryzen: hardware.iter().any(|part| {
                part.kind == PartKind::Cpu
                    && part
                        .facts
                        .first()
                        .and_then(|f| f.value.as_ref())
                        .is_some_and(|name| name.to_ascii_uppercase().contains("RYZEN"))
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub parts: Vec<Part>,
    pub checks: Vec<Check>,
    pub profile: Profile,
    pub issues: Vec<String>,
}

impl Report {
    pub fn build(inv: &Inventory) -> Self {
        use Feed::*;
        let mut parts = Vec::new();
        cpus(&mut parts, inv.get(Cpu));
        graphics(&mut parts, inv.get(Dxgi), inv.get(Video));
        memory(&mut parts, inv.get(Installed), inv.get(Modules));
        disks(&mut parts, inv.get(Storage), inv.get(Drives));
        motherboard(&mut parts, inv.get(Board), inv.get(Bios));
        let profile = Profile::detect(&parts);
        let issues = Feed::ALL
            .iter()
            .filter_map(|&feed| {
                inv.get(feed)
                    .issue
                    .map(|s| format!("{} · {s}", feed.name()))
            })
            .collect();
        Self {
            parts,
            checks: quality::evaluate(inv),
            profile,
            issues,
        }
    }
}
