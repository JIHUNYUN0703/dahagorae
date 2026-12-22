use crate::{
    assessment::Assessment,
    hardware::{Fact, PartKind, Report},
    privacy::safe_label,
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
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub lines: Vec<CardLine>,
    pub assessment: Assessment,
    pub detected_at: String,
    pub version: &'static str,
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
        Self::at(report, memo, "")
    }
    /// Accept only the local timestamp captured with this generation.
    pub fn at(report: &Report, memo: &str, timestamp: &str) -> Result<Self, &'static str> {
        let detected_at = if timestamp.len() == 15
            && timestamp.bytes().enumerate().all(|(i, c)| {
                if i == 8 {
                    c == b'_'
                } else {
                    c.is_ascii_digit()
                }
            }) {
            format!(
                "{}-{}-{} {}:{}:{}",
                &timestamp[..4],
                &timestamp[4..6],
                &timestamp[6..8],
                &timestamp[9..11],
                &timestamp[11..13],
                &timestamp[13..]
            )
        } else {
            "미확인".into()
        };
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
                    let capacity = part
                        .facts
                        .first()
                        .map(field)
                        .unwrap_or_else(|| "미확인".into());
                    let value = if part
                        .facts
                        .first()
                        .is_some_and(|f| f.label == "RAM 모듈 합계")
                    {
                        format!("{capacity} (모듈 합계)")
                    } else {
                        capacity
                    };
                    (value, format!("설정 속도 {}", rates.join(" / ")))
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
        Ok(Self {
            lines,
            assessment: report.assessment.clone(),
            detected_at,
            version: crate::DISPLAY_VERSION,
            memo,
        })
    }
    pub fn text(&self) -> String {
        let mut rows = vec!["【 🐋 다하고래 · PC 출고 카드 】".to_owned(), String::new()];
        rows.push(format!(
            "감지 일시  {} · 다하고래 v{}",
            self.detected_at, self.version
        ));
        rows.push(String::new());
        for line in &self.lines {
            let mut row = format!("{}  {}", line.title, line.value);
            if let Some(detail) = &line.detail {
                row.push_str(" · ");
                row.push_str(detail);
            }
            rows.push(row);
        }
        let a = &self.assessment;
        let summary = a
            .summary
            .iter()
            .map(|s| format!("{} {}", s.label, s.count))
            .collect::<Vec<_>>();
        rows.extend([
            String::new(),
            format!("기본 설정 검수  {}", summary.join(" · ")),
        ]);
        rows.extend(a.attention.iter().cloned());
        rows.push(format!("부품 정보 확인  {}", a.component_summary));
        for finding in &a.components {
            rows.push(format!("{}  {}", finding.level.label(), finding.message));
        }
        rows.push(format!("종합 결과  {}", a.verdict));
        if let Some(memo) = &self.memo {
            rows.extend([
                String::new(),
                "사용자 작성 · 벤치마크 / 세팅 메모".into(),
                memo.replace('\n', "\r\n"),
            ]);
        }
        rows.push(String::new());
        rows.extend(a.scope.map(String::from));
        rows.join("\r\n")
    }
}
