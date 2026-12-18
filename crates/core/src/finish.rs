use crate::settings::{Group, Kind, SETTINGS, Setting, Snapshot, Value, find};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub type Result<T> = std::result::Result<T, &'static str>;
pub const MAX_BACKUP: usize = 32768;
const INVALID: &str = "백업 형식이나 값이 올바르지 않습니다.";
const CHANGED: &str =
    "확인한 이후 값이 변경되었거나 읽을 수 없습니다. 새로 고침 후 다시 확인하세요.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Change {
    pub id: String,
    pub before: Value,
    pub after: Value,
}

/// Version 2 is deliberately wire-compatible with backups made by the WPF version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Journal {
    pub version: u32,
    pub time: String,
    pub restore: bool,
    pub changes: Vec<Change>,
}

pub fn valid_time(t: &str) -> bool {
    if t.len() != 15
        || t.as_bytes()[8] != b'_'
        || !t
            .bytes()
            .enumerate()
            .all(|(i, b)| i == 8 || b.is_ascii_digit())
    {
        return false;
    }
    let part = |i, j| t[i..j].parse::<u32>().unwrap_or(u32::MAX);
    let y = part(0, 4);
    let month = part(4, 6);
    let day = part(6, 8);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match month {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    };
    y > 0 && day > 0 && day <= days && part(9, 11) < 24 && part(11, 13) < 60 && part(13, 15) < 60
}

impl Journal {
    pub fn validate(&self) -> Result<()> {
        if self.version != 2
            || self.changes.is_empty()
            || self.changes.len() > SETTINGS.len()
            || !valid_time(&self.time)
        {
            return Err(INVALID);
        }
        let mut seen = BTreeSet::new();
        for c in &self.changes {
            let s = find(&c.id).ok_or(INVALID)?;
            if !seen.insert(&c.id)
                || !s.valid(&c.before)
                || !s.valid(&c.after)
                || c.before == c.after
                || (!self.restore && c.after != s.desired())
            {
                return Err(INVALID);
            }
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let bytes = serde_json::to_vec_pretty(self).map_err(|_| INVALID)?;
        if bytes.len() > MAX_BACKUP {
            return Err(INVALID);
        }
        Ok(bytes)
    }
    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.is_empty() || data.len() > MAX_BACKUP {
            return Err(INVALID);
        }
        let mut journal: Self = serde_json::from_slice(data).map_err(|_| INVALID)?;
        // Version-2 backups can contain retired settings. They are never
        // eligible for restore or replay, even in a mixed journal.
        const RETIRED: [&str; 6] = [
            "MouseSpeed",
            "MouseThreshold1",
            "MouseThreshold2",
            "SPI_GETMOUSE → SPI_SETMOUSE",
            "AutoGameModeEnabled",
            "HwSchMode",
        ];
        if journal.changes.len() > SETTINGS.len() + RETIRED.len() {
            return Err(INVALID);
        }
        let mut seen = BTreeSet::new();
        if journal.changes.iter().any(|c| !seen.insert(c.id.as_str())) {
            return Err(INVALID);
        }
        journal
            .changes
            .retain(|c| !RETIRED.contains(&c.id.as_str()));
        journal.validate()?;
        Ok(journal)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    changes: Vec<Change>,
    restore: bool,
}
impl Plan {
    pub fn apply(current: &Snapshot, selected: &[Group]) -> Result<Self> {
        let mut changes = vec![];
        for s in SETTINGS.iter().filter(|s| selected.contains(&s.group)) {
            let before = current.get(s);
            if !s.valid(&before) {
                return Err("선택 항목에 미확인 값이 있습니다. 새로 고침하세요.");
            }
            let after = s.desired();
            if before != after {
                changes.push(Change {
                    id: s.name.into(),
                    before,
                    after,
                });
            }
        }
        Ok(Self {
            changes,
            restore: false,
        })
    }
    pub fn restore(current: &Snapshot, backup: &Journal) -> Result<Self> {
        backup.validate()?;
        let mut changes = vec![];
        for s in &SETTINGS {
            let Some(c) = backup.changes.iter().find(|c| c.id == s.name) else {
                continue;
            };
            let before = current.get(s);
            if !s.valid(&before) {
                return Err(CHANGED);
            }
            if before != c.before {
                changes.push(Change {
                    id: c.id.clone(),
                    before,
                    after: c.before.clone(),
                });
            }
        }
        Ok(Self {
            changes,
            restore: true,
        })
    }
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }
    pub fn restoring(&self) -> bool {
        self.restore
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Point {
    Created,
    Reused,
}
pub trait SettingsPort {
    fn read(&self, setting: &Setting) -> Value;
    fn open_admin(&mut self) -> Result<()>;
    fn begin_point(&mut self) -> Result<Point>;
    fn end_point(&mut self) -> Result<()>;
    /// Compare against expected again on the side that writes the value.
    fn write(&mut self, setting: &Setting, expected: &Value, target: &Value) -> Result<()>;
    fn close_admin(&mut self);
}
pub trait BackupPort {
    fn timestamp(&self) -> String;
    /// Return a path only after a durable write and a verified read-back.
    fn save_verified(&mut self, time: &str, bytes: &[u8]) -> Result<String>;
}

fn read(port: &impl SettingsPort, s: &Setting) -> Value {
    let v = port.read(s);
    if s.valid(&v) { v } else { Value::unknown() }
}
pub fn snapshot(port: &impl SettingsPort) -> Snapshot {
    Snapshot(SETTINGS.iter().map(|s| (s.name, read(port, s))).collect())
}

#[derive(Debug, Clone, Serialize)]
pub struct Diff {
    pub change: Change,
    pub path: String,
    pub kind: Kind,
    pub actual: Value,
    pub status: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub success: bool,
    pub message: String,
    pub backup: Option<String>,
    pub restore_point: &'static str,
    pub rows: Vec<Diff>,
    pub recovery_needed: bool,
}

fn rollback(port: &mut impl SettingsPort, attempted: &mut [Diff]) {
    for row in attempted.iter_mut().rev() {
        let c = &row.change;
        let s = find(&c.id).expect("validated setting");
        let current = read(port, s);
        // A concurrent third value must survive an automatic rollback.
        if current == c.after {
            let _ = port.write(s, &c.after, &c.before);
        }
        row.actual = read(port, s);
        row.status = if row.actual != c.before {
            "복구 확인 필요"
        } else if current == c.before {
            "원래 값 유지"
        } else {
            "자동 원복"
        };
    }
}

pub fn execute(
    port: &mut impl SettingsPort,
    backups: &mut impl BackupPort,
    plan: &Plan,
    create_point: bool,
) -> Outcome {
    let mut out = Outcome {
        success: false,
        message: String::new(),
        backup: None,
        restore_point: if create_point {
            "생성 전 중단"
        } else {
            "요청 안 함"
        },
        rows: vec![],
        recovery_needed: false,
    };
    if plan.changes.is_empty() {
        out.success = true;
        out.message = "변경할 값이 없습니다.".into();
        out.restore_point = "변경 없음";
        return out;
    }
    let mut attempted = 0;
    let mut point_open = false;
    let result = (|| -> Result<()> {
        if create_point {
            port.open_admin()?;
        }
        for c in &plan.changes {
            let s = find(&c.id).ok_or(INVALID)?;
            let actual = read(port, s);
            let same = actual == c.before;
            out.rows.push(Diff {
                change: c.clone(),
                path: s.location(),
                kind: s.kind,
                actual,
                status: if same {
                    "미적용"
                } else {
                    "현재 값 불일치"
                },
            });
            if !same {
                return Err(CHANGED);
            }
        }
        let backup = Journal {
            version: 2,
            time: backups.timestamp(),
            restore: plan.restore,
            changes: plan.changes.clone(),
        };
        let path = backups.save_verified(&backup.time, &backup.encode()?)?;
        if path.is_empty() {
            return Err("백업을 검증할 수 없어 설정을 변경하지 않았습니다.");
        }
        out.backup = Some(path);
        if create_point {
            out.restore_point = "생성 미확인";
            let point = port.begin_point()?;
            point_open = true;
            if point == Point::Reused {
                out.restore_point = "새 지점 생성 생략";
                return Err(
                    "Windows가 최근 지점을 재사용해 새 복원 지점이 생성되지 않았습니다. 설정은 변경하지 않았습니다.",
                );
            }
            out.restore_point = "생성 확인";
        }
        for row in &mut out.rows {
            let c = &row.change;
            let s = find(&c.id).ok_or(INVALID)?;
            row.actual = read(port, s);
            if row.actual != c.before {
                row.status = "현재 값 불일치";
                return Err(CHANGED);
            }
            attempted += 1;
            port.write(s, &c.before, &c.after)?;
            row.actual = read(port, s);
            if row.actual != c.after {
                return Err("적용한 값이 목표값과 일치하지 않습니다.");
            }
            row.status = if plan.restore {
                "복원 완료"
            } else {
                "적용 완료"
            };
        }
        for row in &mut out.rows {
            row.actual = read(port, find(&row.change.id).ok_or(INVALID)?);
            if row.actual != row.change.after {
                return Err("최종 확인 중 값이 바뀌었습니다.");
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => {
            out.success = true;
            out.message = format!(
                "{} 완료 · {}개 값을 다시 읽어 확인했습니다.",
                if plan.restore { "복원" } else { "적용" },
                out.rows.len()
            );
        }
        Err(message) => {
            rollback(port, &mut out.rows[..attempted]);
            out.message = message.into();
            for (index, row) in out.rows.iter_mut().enumerate() {
                if let Some(s) = find(&row.change.id) {
                    row.actual = read(port, s);
                }
                if index < attempted && row.actual != row.change.before {
                    row.status = "복구 확인 필요";
                    out.recovery_needed = true;
                }
            }
            if attempted > 0 {
                out.message.push_str(if out.recovery_needed {
                    " 복구 결과와 백업을 확인하세요."
                } else {
                    " 원래 값 유지를 확인했습니다."
                });
            }
        }
    }
    if point_open && port.end_point().is_err() {
        out.restore_point = "생성 후 종료 상태 미확인";
    }
    if create_point {
        port.close_admin();
    }
    out
}
