//! One shareable verdict. Provider diagnostics and arbitrary device names never
//! enter this projection. Finding messages use fixed labels and measured values.
use crate::{
    hardware::{Part, PartKind},
    quality::{Check, Level},
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum IssueCode {
    CpuDetails,
    CpuPartial,
    RamCapacityMismatch,
    RamModulesUnavailable,
    RamModulesPartial,
    GpuBasicAdapter,
    GpuUnavailable,
    GpuModel,
    GpuMemory,
    GpuMemoryLabelMismatch,
    GpuSharedMemory,
    GpuPartial,
    DiskDetails,
    DiskPartial,
    DiskCountDifference,
    BoardModel,
    BiosVersion,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub code: IssueCode,
    pub part: PartKind,
    pub target: String,
    pub level: Level,
    pub message: String,
    pub advice: &'static str,
}

impl Part {
    pub(crate) fn finding(&self, code: IssueCode, message: impl Into<String>) -> Finding {
        use IssueCode::*;
        let advice = match code {
            CpuDetails | CpuPartial => "작업 관리자에서 CPU 모델과 코어 수를 확인하세요.",
            RamCapacityMismatch => "BIOS의 설치 용량과 실제 슬롯별 모듈 용량을 대조하세요.",
            RamModulesUnavailable | RamModulesPartial => {
                "다시 감지하거나 BIOS에서 슬롯별 용량을 확인하세요."
            }
            GpuBasicAdapter => "장치 관리자에서 그래픽 드라이버와 장치 모델을 확인하세요.",
            GpuUnavailable | GpuModel | GpuPartial => {
                "장치 관리자에서 디스플레이 어댑터 목록을 확인하세요."
            }
            GpuMemory | GpuMemoryLabelMismatch => {
                "작업 관리자에서 전용 GPU 메모리를 확인하세요. 공유 메모리는 제외합니다."
            }
            GpuSharedMemory => {
                "내장 그래픽은 시스템 메모리를 공유할 수 있습니다. 작업 관리자에서 메모리 종류를 확인하세요."
            }
            DiskDetails | DiskPartial => "디스크 관리와 제조사 도구에서 물리 디스크를 확인하세요.",
            DiskCountDifference => {
                "가상 디스크, 외장 장치, 저장소 공간·RAID 구성으로 수량이 다를 수 있습니다. 디스크 관리에서 실제 장착 디스크를 확인하세요."
            }
            BoardModel | BiosVersion => "Windows 시스템 정보에서 보드와 BIOS 정보를 확인하세요.",
        };
        Finding {
            code,
            part: self.kind,
            target: self.title.clone(),
            level: match code {
                RamCapacityMismatch | GpuMemoryLabelMismatch => Level::Warning,
                GpuSharedMemory | DiskCountDifference => Level::Info,
                _ => Level::Unknown,
            },
            message: message.into(),
            advice,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize)]
pub struct Count {
    pub level: Level,
    pub label: &'static str,
    pub count: usize,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    pub level: Level,
    pub verdict: &'static str,
    pub summary: Vec<Count>,
    pub attention: Vec<String>,
    pub components: Vec<Finding>,
    pub component_summary: String,
    pub scope: [&'static str; 2],
}

// Never add the two groups together. One missing feed can make multiple
// settings unknown, but the underlying component issue is counted only once.
const PRIORITY: [Level; 5] = [
    Level::Warning,
    Level::Unknown,
    Level::Review,
    Level::Info,
    Level::Good,
];

impl Assessment {
    pub(crate) fn evaluate(checks: &[Check], mut components: Vec<Finding>) -> Self {
        let mut seen = std::collections::HashSet::new();
        components.retain(|f| seen.insert((f.code, f.target.clone())));
        components.sort_by_key(|f| PRIORITY.iter().position(|&level| level == f.level));

        let mut summary = Vec::new();
        for level in Level::ALL {
            let count = checks.iter().filter(|c| c.level == level).count();
            if count != 0 || !matches!(level, Level::Info | Level::Unknown) {
                summary.push(Count {
                    level,
                    label: level.label(),
                    count,
                });
            }
        }
        let mut attention = Vec::new();
        let mut component_counts = Vec::new();
        for level in PRIORITY.into_iter().filter(|&l| l != Level::Good) {
            // Use safe captions only. E.g. the driver check's detail can
            // contain a machine-specific device name.
            attention.extend(
                checks
                    .iter()
                    .filter(|c| c.level == level)
                    .map(Check::card_caption)
                    .map(|caption| format!("{}  {caption}", level.label())),
            );
            let count = components.iter().filter(|f| f.level == level).count();
            if count > 0 {
                component_counts.push(format!("{} {count}건", level.label()));
            }
        }
        let level = PRIORITY
            .into_iter()
            .find(|&level| {
                checks.iter().any(|c| c.level == level)
                    || components.iter().any(|f| f.level == level)
            })
            .unwrap_or(Level::Unknown);
        Self {
            level,
            verdict: match level {
                Level::Warning | Level::Review | Level::Unknown => "출고 전 확인 필요",
                Level::Info => "안내 사항 있음",
                Level::Good => "점검 범위 내 특이사항 없음",
            },
            summary,
            attention,
            components,
            component_summary: if component_counts.is_empty() {
                "특이사항 없음".into()
            } else {
                component_counts.join(" · ")
            },
            scope: [
                "Windows 기본 설정 및 부품 정보 기준",
                "온도·부하·하드웨어 안정성 테스트 미실시",
            ],
        }
    }
}
