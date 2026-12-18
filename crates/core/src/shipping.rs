use crate::{
    hardware::{Fact, PartKind, Report},
    privacy::safe_label,
    quality::Level,
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CardLine {
    pub title: String,
    pub kind: PartKind,
    pub value: String,
    pub detail: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Count {
    pub level: Level,
    pub label: &'static str,
    pub count: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct Card {
    pub lines: Vec<CardLine>,
    pub summary: Vec<Count>,
    pub attention: Vec<String>,
    pub memo: Option<String>,
}

fn field(fact: &Fact) -> String {
    fact.value
        .as_deref()
        .and_then(safe_label)
        .unwrap_or_else(|| "미확인".into())
}

impl Card {
    pub fn create(report: &Report, memo: &str) -> Result<Self, &'static str> {
        if memo.encode_utf16().count() > 160 {
            return Err("메모는 160자까지 입력할 수 있습니다.");
        }
        let memo = if memo.trim().is_empty() {
            None
        } else {
            const BLOCKED: &str = "개인정보나 식별자로 보이는 내용을 지워 주세요.";
            // Screen the entire memo before and after splitting so that a
            // newline cannot be used to split an identifier across two lines.
            safe_label(memo).ok_or(BLOCKED)?;
            let text = memo
                .split(['\r', '\n'])
                .filter(|line| !line.trim().is_empty())
                .map(|line| safe_label(line).ok_or(BLOCKED))
                .collect::<Result<Vec<_>, _>>()?
                .join("\n");
            safe_label(&text).ok_or(BLOCKED)?;
            Some(text)
        };
        let mut lines = Vec::new();
        // Export only the selected component fields. Never export a diagnostic's detail or source.
        for part in &report.parts {
            let get = |label| {
                part.facts
                    .iter()
                    .find(|f| f.label == label)
                    .map(field)
                    .unwrap_or_else(|| "미확인".into())
            };
            let mut title = part.title.clone();
            let (value, detail) = match part.kind {
                PartKind::Cpu => (
                    get("모델명"),
                    format!(
                        "물리 코어 {} · 논리 프로세서 {}",
                        get("물리 코어"),
                        get("논리 프로세서")
                    ),
                ),
                PartKind::Gpu => (get("모델명"), format!("전용 VRAM {}", get("전용 VRAM"))),
                PartKind::Ram => {
                    title = "RAM".into();
                    let rates = part
                        .facts
                        .iter()
                        .filter(|f| f.label.starts_with("모듈 ") && f.label.ends_with("설정 속도"))
                        .map(field)
                        .collect::<Vec<_>>();
                    (
                        get("설치된 RAM"),
                        format!("설정 속도 {}", rates.join(" / ")),
                    )
                }
                PartKind::Disk => (
                    get("모델명"),
                    format!("{} · {}", get("전체 용량"), get("저장 방식")),
                ),
                PartKind::Board => {
                    for f in &part.facts {
                        if f.label.starts_with("보드 모델") || f.label.starts_with("BIOS 버전")
                        {
                            lines.push(CardLine {
                                title: f.label.replace("보드 모델", "메인보드"),
                                kind: part.kind,
                                value: field(f),
                                detail: None,
                            });
                        }
                    }
                    continue;
                }
            };
            lines.push(CardLine {
                title,
                kind: part.kind,
                value,
                detail: Some(detail),
            });
        }
        let mut summary = vec![];
        let mut attention = vec![];
        for level in Level::ALL {
            let count = report.checks.iter().filter(|c| c.level == level).count();
            if count > 0 || !matches!(level, Level::Info | Level::Unknown) {
                summary.push(Count {
                    level,
                    label: level.label(),
                    count,
                });
            }
        }
        for level in [Level::Warning, Level::Review, Level::Unknown, Level::Info] {
            let titles = report
                .checks
                .iter()
                .filter(|c| c.level == level)
                .map(|c| {
                    if level == Level::Info && c.title == "Secure Boot" {
                        "Secure Boot 비활성"
                    } else {
                        c.title
                    }
                })
                .collect::<Vec<_>>();
            if !titles.is_empty() {
                attention.push(format!("{}  {}", level.label(), titles.join(", ")));
            }
        }
        Ok(Self {
            lines,
            summary,
            attention,
            memo,
        })
    }
    pub fn text(&self) -> String {
        let mut rows = vec!["【 🐋 다하고래 · PC 출고 카드 】".to_owned(), String::new()];
        for line in &self.lines {
            let mut row = format!("{}  {}", line.title, line.value);
            if let Some(detail) = &line.detail {
                row.push_str(" · ");
                row.push_str(detail);
            }
            rows.push(row);
        }
        let summary = self
            .summary
            .iter()
            .map(|s| format!("{} {}", s.label, s.count))
            .collect::<Vec<_>>();
        rows.extend([String::new(), format!("자동 검수  {}", summary.join(" · "))]);
        rows.extend(self.attention.iter().cloned());
        if let Some(memo) = &self.memo {
            rows.extend([
                String::new(),
                "벤치마크 / 세팅 메모".into(),
                memo.replace('\n', "\r\n"),
            ]);
        }
        rows.join("\r\n")
    }
}
