use crate::{
    assessment::{Assessment, Finding, IssueCode::*},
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

fn cpus(out: &mut Vec<Part>, data: &Reading, findings: &mut Vec<Finding>) {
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
        if let Some(missing) = p.missing_fields() {
            findings.push(p.finding(CpuDetails, format!("{} {missing} 미확인", p.title)));
        } else if i == 0 && data.issue.is_some() && row.text("Name").is_some() {
            findings.push(p.finding(CpuPartial, "CPU 목록 일부 미확인"));
        }
        out.push(p);
    }
}

impl Part {
    fn missing_fields(&self) -> Option<String> {
        let labels = self
            .facts
            .iter()
            .filter(|f| f.value.is_none())
            .map(|f| f.label.as_str())
            .collect::<Vec<_>>();
        (!labels.is_empty()).then(|| labels.join("·"))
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

fn basic_display(s: &str) -> bool {
    s.to_ascii_lowercase().contains("basic display adapter") || s.contains("기본 디스플레이 어댑터")
}

fn gpu_name(s: &str) -> String {
    if basic_display(s) {
        return "BASICDISPLAYADAPTER".into();
    }
    s.to_ascii_uppercase()
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace(['®', '™'], "")
        .split_whitespace()
        .collect::<String>()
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

struct Adapter<'a> {
    row: &'a Row,
    native: bool,
    wmi_label: Option<u16>,
}

// A driver SKU can span several physical variants (e.g. GTX 1060 3GB/6GB).
// Compare explicit model labels only, never infer a capacity from a driver ID.
fn memory_label(name: &str) -> Option<u16> {
    static GB: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?i)\b([0-9]{1,3})\s*GB\b").unwrap());
    GB.captures(name)?[1].parse().ok()
}

// The 1060 has two commonly labelled capacities on one driver SKU. Only use
// an exact dedicated size for a confirmed discrete adapter. Do not round a
// reservation, use shared memory or substitute the 32-bit WMI AdapterRAM.
fn measured_1060(row: &Row) -> Option<u16> {
    let size = match row.positive("DedicatedVideoMemory")? {
        bytes if bytes == 3 << 30 => 3,
        bytes if bytes == 6 << 30 => 6,
        _ => return None,
    };
    (row.num("Integrated") == Some(0)
        && (crate::drivers::alias_matches(row, "GTX 1060")
            || crate::drivers::alias_matches(row, "GTX 1060 Laptop GPU")))
    .then_some(size)
}

fn adapters<'a>(dxgi: &'a Reading, wmi: &'a Reading) -> Vec<Adapter<'a>> {
    let from_wmi = |row| Adapter {
        row,
        native: false,
        wmi_label: None,
    };
    let mut devices: Vec<_> = dxgi_gpus(dxgi)
        .map(|row| Adapter {
            row,
            native: true,
            wmi_label: None,
        })
        .collect();
    let mut unmatched: Vec<_> = (0..devices.len()).collect();
    let mut named: Vec<Option<(&'a Row, String)>> = Vec::new();
    let mut unnamed = Vec::new();
    for row in video_gpus(wmi) {
        match row.text("Name") {
            Some(name) => named.push(Some((row, name))),
            None => unnamed.push(row),
        }
    }
    let consume =
        |devices: &mut [Adapter<'a>], unmatched: &mut Vec<usize>, pos: usize, wmi_name: &str| {
            let device = &mut devices[unmatched.remove(pos)];
            device.wmi_label = memory_label(wmi_name);
        };
    // An exact match between two unlabeled names can create a false conflict
    // elsewhere. Pair explicit capacities first, then pairs with one label,
    // then unlabeled exact names and finally any remaining model aliases.
    for pass in 0..5 {
        for entry in &mut named {
            let Some((_, name)) = entry.as_ref() else {
                continue;
            };
            let wmi_mem = memory_label(name);
            let pos = match pass {
                0 | 3 => {
                    if (pass == 0) != wmi_mem.is_some() {
                        continue;
                    }
                    let key = gpu_name(name);
                    unmatched.iter().position(|&i| {
                        devices[i]
                            .row
                            .text("Name")
                            .is_some_and(|s| gpu_name(&s) == key)
                    })
                }
                1 | 2 => unmatched.iter().position(|&i| {
                    let row = devices[i].row;
                    let dxgi_mem = row
                        .text("Name")
                        .and_then(|s| memory_label(&s))
                        .or_else(|| measured_1060(row));
                    let compatible = match (dxgi_mem, wmi_mem) {
                        (Some(a), Some(b)) => pass == 1 && a == b,
                        (None, None) => false,
                        _ => pass == 2,
                    };
                    compatible && crate::drivers::alias_matches(devices[i].row, name)
                }),
                _ => unmatched
                    .iter()
                    .position(|&i| crate::drivers::alias_matches(devices[i].row, name)),
            };
            if let Some(pos) = pos {
                consume(&mut devices, &mut unmatched, pos, name);
                *entry = None;
            }
        }
    }
    for (row, _) in named.into_iter().flatten() {
        if let Some(slot) = unmatched
            .iter()
            .position(|&i| devices[i].row.text("Name").is_none())
        {
            // Keep only the source that knows the name. Never transfer VRAM
            // from an unidentified adapter, including in mixed GPU systems.
            devices[unmatched.remove(slot)] = from_wmi(row);
        } else {
            devices.push(from_wmi(row));
        }
    }
    // An unnamed secondary row is not a second GPU if the primary feed
    // already accounts for it. Do not attach VRAM to an unverified model.
    devices.extend(unnamed.into_iter().skip(unmatched.len()).map(from_wmi));
    devices
}

pub(crate) fn graphics(
    out: &mut Vec<Part>,
    dxgi: &Reading,
    wmi: &Reading,
    findings: &mut Vec<Finding>,
) {
    let mut devices = adapters(dxgi, wmi);
    let empty = Row::default();
    let unavailable = devices.is_empty();
    if unavailable {
        devices.push(Adapter {
            row: &empty,
            native: false,
            wmi_label: None,
        });
    }
    for (
        i,
        &Adapter {
            row,
            native,
            wmi_label,
        },
    ) in devices.iter().enumerate()
    {
        let mut p = Part::new(PartKind::Gpu, numbered("GPU", i, devices.len()));
        let raw_name = row.text("Name");
        let basic = raw_name.as_deref().is_some_and(basic_display);
        let name = raw_name.filter(|_| !basic);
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
        let shared = p.integrated == Some(true);
        if native {
            let dxgi_label = name.as_deref().and_then(memory_label);
            // Prefer a direct label conflict. Otherwise compare the measured
            // size with the available label, reporting at most once per GPU.
            if let (Some(a), Some(b)) = (dxgi_label, wmi_label)
                && a != b
            {
                findings.push(p.finding(
                    GpuMemoryLabelMismatch,
                    format!(
                        "{} 모델명 메모리 표기 불일치 · DXGI {a} GB / WMI {b} GB",
                        p.title
                    ),
                ));
            } else if let Some(b) = wmi_label.or(dxgi_label)
                && let Some(a) = measured_1060(row).filter(|&a| a != b)
            {
                let source = if wmi_label.is_some() {
                    "WMI"
                } else {
                    "DXGI 모델명"
                };
                findings.push(p.finding(
                    GpuMemoryLabelMismatch,
                    format!(
                        "{} 전용 VRAM과 모델명 표기 불일치 · DXGI {a} GiB / {source} {b} GB",
                        p.title
                    ),
                ));
            }
        }
        let likely_shared = p.integrated.is_none()
            && name
                .as_deref()
                .is_some_and(crate::drivers::integrated_label);
        if unavailable && (dxgi.issue.is_some() || wmi.issue.is_some()) {
            findings.push(p.finding(GpuUnavailable, "GPU 조회 실패 · 모델과 전용 VRAM 미확인"));
        } else if basic {
            findings.push(p.finding(
                GpuBasicAdapter,
                format!(
                    "{} · Windows 기본 디스플레이 어댑터 사용 중, 실제 모델 미확인",
                    p.title
                ),
            ));
        } else if name.is_none() {
            findings.push(p.finding(GpuModel, format!("{} 모델명 미확인", p.title)));
        } else if vram.is_none() && likely_shared {
            findings.push(p.finding(
                GpuSharedMemory,
                format!(
                    "{} 전용 VRAM 미확인 · 내장형은 공유 메모리 사용 가능",
                    p.title
                ),
            ));
        } else if vram.is_none() && !shared {
            findings.push(p.finding(GpuMemory, format!("{} 전용 VRAM 미확인", p.title)));
        }
        if i == 0
            && !unavailable
            && dxgi.incomplete()
            && wmi.incomplete()
            && (dxgi.issue.is_some() && !dxgi.rows.is_empty()
                || wmi.issue.is_some() && !wmi.rows.is_empty())
        {
            findings.push(p.finding(GpuPartial, "그래픽 장치 목록 일부 미확인"));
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
        if vram.is_none() && shared {
            p.add(
                "전용 VRAM",
                Some("별도 용량 미확인 · 공유 메모리 제외".into()),
                "DXGI · DedicatedVideoMemory",
            );
        } else {
            p.capacity("전용 VRAM", vram, "DXGI · DedicatedVideoMemory");
        }
        out.push(p);
    }
}

fn memory(
    out: &mut Vec<Part>,
    installed: &Reading,
    modules: &Reading,
    findings: &mut Vec<Finding>,
) {
    let mut p = Part::new(PartKind::Ram, "메모리".into());
    let total = installed
        .single()
        .filter(|_| installed.issue.is_none())
        .and_then(|r| r.positive("Bytes"));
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
            let (mut a, mut b) = (bytes(n, false), bytes(m, false));
            if a == b {
                // If GiB rounding hides the difference, show the exact evidence.
                a = format!("{n} B");
                b = format!("{m} B");
            }
            findings.push(p.finding(
                RamCapacityMismatch,
                format!("설치 RAM {a} / 모듈 합계 {b} — 용량 정보 불일치"),
            ));
            "GetPhysicallyInstalledSystemMemory"
        }
        (Some(_), _) => "GetPhysicallyInstalledSystemMemory",
        (None, Some(_)) => "Win32_PhysicalMemory.Capacity 합계",
        _ => "GetPhysicallyInstalledSystemMemory / 모듈 합계",
    };
    if sum.is_none() {
        findings.push(if modules.rows.is_empty() {
            p.finding(RamModulesUnavailable, "RAM 모듈 조회 불가 · 합계 미확인")
        } else {
            p.finding(RamModulesPartial, "RAM 모듈 일부만 조회 · 합계 미확인")
        });
    }
    p.capacity(
        if total.is_none() && sum.is_some() {
            "RAM 모듈 합계"
        } else {
            "설치된 RAM"
        },
        total.or(sum),
        source,
    );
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

fn disks(out: &mut Vec<Part>, storage: &Reading, drives: &Reading, findings: &mut Vec<Finding>) {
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
        if let Some(missing) = p.missing_fields() {
            findings.push(p.finding(DiskDetails, format!("{} {missing} 미확인", p.title)));
        }
        if i == 0 && data.issue.is_some() && !data.rows.is_empty() {
            findings.push(p.finding(DiskPartial, "물리 디스크 목록 일부 미확인"));
        }
        if i == 0
            && !storage.incomplete()
            && !drives.incomplete()
            && storage.rows.len() != drives.rows.len()
        {
            findings.push(p.finding(
                DiskCountDifference,
                format!(
                    "물리 디스크 조회 수량 차이 · {} {}개 / {} {}개",
                    Feed::Storage.name(),
                    storage.rows.len(),
                    Feed::Drives.name(),
                    drives.rows.len()
                ),
            ));
        }
        out.push(p);
    }
}

fn motherboard(out: &mut Vec<Part>, board: &Reading, bios: &Reading, findings: &mut Vec<Finding>) {
    let mut p = Part::new(PartKind::Board, "메인보드".into());
    for (data, label, key, extra, source, code) in [
        (
            board,
            "보드 모델",
            "Product",
            "BaseBoardProduct",
            "Win32_BaseBoard.Product",
            BoardModel,
        ),
        (
            bios,
            "BIOS 버전",
            "SMBIOSBIOSVersion",
            "BIOSVersion",
            "Win32_BIOS.SMBIOSBIOSVersion",
            BiosVersion,
        ),
    ] {
        let mut incomplete = false;
        for (i, row) in data.entries().enumerate() {
            let primary = row.text(key);
            let alt = row.text(extra);
            let from = if primary.is_none() && alt.is_some() {
                format!("레지스트리 · {extra}")
            } else {
                source.into()
            };
            incomplete |= alt.is_none() && (primary.is_none() || data.issue.is_some());
            p.add(numbered(label, i, data.rows.len()), primary.or(alt), from);
        }
        if incomplete {
            findings.push(p.finding(code, format!("{label} 미확인")));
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
    pub assessment: Assessment,
    pub profile: Profile,
    pub issues: Vec<String>,
}

impl Report {
    pub fn has_measurements(&self) -> bool {
        self.parts
            .iter()
            .flat_map(|p| &p.facts)
            .any(|f| f.value.is_some())
            || self
                .checks
                .iter()
                .any(|c| c.level != quality::Level::Unknown)
    }

    pub fn build(inv: &Inventory) -> Self {
        use Feed::*;
        let mut parts = Vec::new();
        let mut findings = Vec::new();
        cpus(&mut parts, inv.get(Cpu), &mut findings);
        graphics(&mut parts, inv.get(Dxgi), inv.get(Video), &mut findings);
        memory(
            &mut parts,
            inv.get(Installed),
            inv.get(Modules),
            &mut findings,
        );
        disks(&mut parts, inv.get(Storage), inv.get(Drives), &mut findings);
        motherboard(&mut parts, inv.get(Board), inv.get(Bios), &mut findings);
        let checks = quality::evaluate(inv);
        let assessment = Assessment::evaluate(&checks, findings);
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
            checks,
            assessment,
            profile,
            issues,
        }
    }
}
