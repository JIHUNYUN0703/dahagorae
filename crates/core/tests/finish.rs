use dahagorae_core::{finish::*, settings::*};
use std::collections::BTreeMap;

#[derive(Default)]
struct Store {
    fail: bool,
    saves: Vec<Vec<u8>>,
}
impl BackupPort for Store {
    fn timestamp(&self) -> String {
        "20261217_030104".into()
    }
    fn save_verified(&mut self, _: &str, data: &[u8]) -> Result<String> {
        if self.fail {
            return Err("백업 실패");
        }
        assert_eq!(Journal::decode(data)?.encode()?, data);
        self.saves.push(data.to_vec());
        Ok("backup.json".into())
    }
}
#[derive(Default)]
struct Fake {
    data: BTreeMap<&'static str, Value>,
    ops: Vec<&'static str>,
    fail_on: Option<usize>,
    concurrent: bool,
    admin: bool,
    cancel: bool,
    point: Option<Point>,
    stopped: bool,
    finish_fail: bool,
}
impl Fake {
    fn stock() -> Self {
        let mut f = Self::default();
        for (name, v) in [
            ("HideFileExt", Value::dword(1)),
            ("SearchboxTaskbarMode", Value::dword(3)),
        ] {
            f.data.insert(name, v);
        }
        f
    }
}
impl SettingsPort for Fake {
    fn read(&self, s: &Setting) -> Value {
        self.data
            .get(s.name)
            .cloned()
            .unwrap_or_else(Value::missing)
    }
    fn open_admin(&mut self) -> Result<()> {
        if self.cancel {
            return Err("UAC 취소");
        }
        self.admin = true;
        Ok(())
    }
    fn begin_point(&mut self) -> Result<Point> {
        assert!(self.admin);
        self.point.ok_or("복원 지점 실패")
    }
    fn end_point(&mut self) -> Result<()> {
        self.stopped = true;
        if self.finish_fail {
            Err("종료 실패")
        } else {
            Ok(())
        }
    }
    fn write(&mut self, s: &Setting, before: &Value, target: &Value) -> Result<()> {
        assert!(s.valid(target));
        assert_eq!(&self.read(s), before);
        self.ops.push(s.name);
        if target.kind == Kind::Missing {
            self.data.remove(s.name);
        } else {
            self.data.insert(s.name, target.clone());
        }
        if self.fail_on == Some(self.ops.len()) {
            if self.concurrent {
                self.data.insert("HideFileExt", Value::dword(42));
            }
            return Err("쓰기 실패");
        }
        Ok(())
    }
    fn close_admin(&mut self) {
        self.admin = false;
    }
}
#[test]
fn only_the_four_common_groups_can_reach_preview_backup_and_write() {
    let mut port = Fake::stock();
    let base = snapshot(&port);
    let preset = base.presets();
    assert_eq!(preset.len(), 4);
    assert!(preset.iter().all(|p| p.selected && p.readable));
    assert_eq!(
        serde_json::to_value(preset.iter().map(|p| p.id).collect::<Vec<_>>()).unwrap(),
        serde_json::json!(["extensions", "suggestions", "widgets", "search"])
    );
    let expected = [
        "HideFileExt",
        "SystemPaneSuggestionsEnabled",
        "SubscribedContent-338388Enabled",
        "SubscribedContent-338389Enabled",
        "SoftLandingEnabled",
        "TaskbarDa",
        "SearchboxTaskbarMode",
    ];
    assert_eq!(SETTINGS.map(|s| s.name), expected);
    assert!(
        SETTINGS
            .iter()
            .all(|s| s.location().starts_with(r"HKCU\") && s.kind == Kind::Dword)
    );
    let plan = Plan::apply(&base, &Group::ALL).unwrap();
    assert_eq!(
        plan.changes()
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    let mut store = Store::default();
    let result = execute(&mut port, &mut store, &plan, false);
    assert!(result.success);
    assert_eq!(port.ops, expected);
    assert_eq!(
        Journal::decode(&store.saves[0]).unwrap().changes,
        plan.changes()
    );
    for old in ["mouse", "game", "hags"] {
        assert!(serde_json::from_value::<Group>(serde_json::json!(old)).is_err());
    }
}
#[test]
fn apply_snapshot_restore_and_redo_restore() {
    let mut f = Fake::stock();
    f.point = Some(Point::Created);
    let mut b = Store::default();
    let original = snapshot(&f);
    let plan = Plan::apply(&original, &Group::ALL).unwrap();
    assert_eq!(plan.changes().len(), 7);
    let result = execute(&mut f, &mut b, &plan, true);
    assert!(result.success && f.stopped && !f.admin);
    assert!(result.rows.iter().all(|r| r.change.after == r.actual));
    let changed = snapshot(&f);
    assert_eq!(
        f.read(find("SearchboxTaskbarMode").unwrap()),
        Value::dword(1)
    );
    let noop = Plan::apply(&changed, &Group::ALL).unwrap();
    assert!(noop.changes().is_empty() && execute(&mut f, &mut b, &noop, true).success);
    assert_eq!(b.saves.len(), 1);
    let undo = Plan::restore(&changed, &Journal::decode(&b.saves[0]).unwrap()).unwrap();
    assert!(execute(&mut f, &mut b, &undo, false).success);
    assert_eq!(snapshot(&f), original);
    assert_eq!(
        f.read(find("SearchboxTaskbarMode").unwrap()),
        Value::dword(3)
    );
    assert_eq!(b.saves.len(), 2);
    let redo = Plan::restore(&original, &Journal::decode(&b.saves[1]).unwrap()).unwrap();
    assert!(execute(&mut f, &mut b, &redo, false).success);
    assert_eq!(snapshot(&f), changed);
}
#[test]
fn missing_and_unknown_are_not_zero() {
    let mut f = Fake::stock();
    f.data.insert("TaskbarDa", Value::dword(0));
    f.data.insert("SoftLandingEnabled", Value::text("0"));
    let base = snapshot(&f);
    assert!(!base.presets()[1].readable);
    assert!(Plan::apply(&base, &[Group::Suggestions]).is_err());
    assert!(
        Plan::apply(&base, &[Group::Widgets])
            .unwrap()
            .changes()
            .is_empty()
    );
    f.data.remove("TaskbarDa");
    assert_eq!(
        Plan::apply(&snapshot(&f), &[Group::Widgets, Group::Widgets])
            .unwrap()
            .changes()
            .len(),
        1
    );
}
#[test]
fn backup_failure_uac_cancel_point_failure_or_reuse_blocks_writes() {
    for case in 0..4 {
        let mut f = Fake::stock();
        let mut b = Store::default();
        match case {
            0 => b.fail = true,
            1 => f.cancel = true,
            2 => f.point = None,
            _ => f.point = Some(Point::Reused),
        }
        let plan = Plan::apply(&snapshot(&f), &Group::ALL).unwrap();
        let out = execute(&mut f, &mut b, &plan, true);
        assert!(!out.success && f.ops.is_empty() && !f.admin);
        assert_eq!(f.stopped, case == 3);
        assert_eq!(b.saves.is_empty(), case < 2);
    }
}
#[test]
fn no_admin_when_applying_user_values_without_point() {
    let mut f = Fake::stock();
    f.cancel = true;
    let plan = Plan::apply(&snapshot(&f), &[Group::Extensions]).unwrap();
    assert!(execute(&mut f, &mut Store::default(), &plan, false).success);
}
#[test]
fn stale_preview_aborts_without_writing() {
    let mut f = Fake::stock();
    let plan = Plan::apply(&snapshot(&f), &Group::ALL).unwrap();
    f.data.insert("SearchboxTaskbarMode", Value::dword(2));
    let mut b = Store::default();
    assert!(!execute(&mut f, &mut b, &plan, false).success);
    assert!(f.ops.is_empty() && b.saves.is_empty());
}
#[test]
fn rollback_reverses_attempts_including_partial_failure_and_preserves_concurrent_edits() {
    for concurrent in [false, true] {
        let mut f = Fake::stock();
        f.concurrent = concurrent;
        f.fail_on = Some(3);
        let before = snapshot(&f);
        let plan = Plan::apply(&before, &Group::ALL).unwrap();
        let out = execute(&mut f, &mut Store::default(), &plan, false);
        assert!(!out.success);
        assert_eq!(out.recovery_needed, concurrent);
        assert_eq!(f.ops[2], f.ops[3]);
        assert_eq!(f.ops[1], f.ops[4]);
        if concurrent {
            assert_eq!(f.data["HideFileExt"], Value::dword(42));
            assert_eq!(f.ops.len(), 5);
        } else {
            assert_eq!(before, snapshot(&f));
            assert_eq!(f.ops[0], f.ops[5]);
        }
    }
}
#[test]
fn point_end_failure_is_reported() {
    let mut f = Fake::stock();
    f.point = Some(Point::Created);
    f.finish_fail = true;
    let plan = Plan::apply(&snapshot(&f), &[Group::Extensions]).unwrap();
    let result = execute(&mut f, &mut Store::default(), &plan, true);
    assert!(result.success && result.restore_point.contains("미확인"));
}
#[test]
fn v02_json_strict_validation() {
    let json = r#"{"Version":2,"Time":"20240229_235959","Restore":false,"Changes":[{"Id":"SearchboxTaskbarMode","Before":{"Kind":"missing","Data":null},"After":{"Kind":"REG_DWORD","Data":"1"}}]}"#;
    let mut good = Journal::decode(json.as_bytes()).unwrap();
    assert_eq!(Journal::decode(&good.encode().unwrap()).unwrap(), good);
    for bad in [
        json.replace("2024", "2025"),
        json.replace("235959", "240000"),
        json.replace("SearchboxTaskbarMode", "Run"),
        json.replace("REG_DWORD", "REG_SZ"),
        json.replace("\"1\"", "\"9\""),
        json.replace("null", "\"0\""),
        json.replace(",\"Data\":null", ""),
        json.replace("\"Version\"", "\"Extra\":0,\"Version\""),
        json.replace("false", "null"),
    ] {
        assert!(Journal::decode(bad.as_bytes()).is_err(), "{bad}");
    }
    good.changes.push(good.changes[0].clone());
    assert!(good.encode().is_err());
    assert!(Journal::decode(&vec![0; MAX_BACKUP + 1]).is_err());
}
#[test]
fn v02_signed_dword_backup_restores_the_same_32_bits() {
    let original = r#"{"Version":2,"Time":"20240229_235959","Restore":false,"Changes":[{"Id":"HideFileExt","Before":{"Kind":"REG_DWORD","Data":"-1"},"After":{"Kind":"REG_DWORD","Data":"0"}}]}"#;
    let journal = Journal::decode(original.as_bytes()).unwrap();
    let mut current = Snapshot::default();
    current.0.insert("HideFileExt", Value::dword(0));
    let restore = Plan::restore(&current, &journal).unwrap();
    assert_eq!(restore.changes()[0].after.as_dword(), Some(u32::MAX));
    assert_eq!(
        Value::dword(0x8000_0000).data.as_deref(),
        Some("-2147483648")
    );
    assert_eq!(journal.changes[0].before, Value::dword(u32::MAX));
    assert_eq!(
        Journal::decode(&journal.encode().unwrap()).unwrap(),
        journal
    );
    for bad in ["-0", "-01", "+1", "2147483648", "-2147483649"] {
        assert!(Journal::decode(original.replace("-1", bad).as_bytes()).is_err());
    }
}
#[test]
fn old_backups_never_reintroduce_retired_values_even_on_restore() {
    let mut rows = vec![];
    for (id, kind, before, after) in [
        ("AutoGameModeEnabled", "REG_DWORD", "0", "1"),
        ("HwSchMode", "REG_DWORD", "1", "2"),
        ("MouseSpeed", "REG_SZ", "1", "0"),
        ("MouseThreshold1", "REG_SZ", "6", "0"),
        ("MouseThreshold2", "REG_SZ", "10", "0"),
        ("SPI_GETMOUSE → SPI_SETMOUSE", "SPI", "6,10,1", "0,0,0"),
    ] {
        assert!(find(id).is_none());
        rows.push(serde_json::json!({"Id":id, "Before":{"Kind":kind, "Data":before}, "After":{"Kind":kind,"Data":after}}));
    }
    let decode = |rows: &[serde_json::Value]| {
        Journal::decode(
            &serde_json::to_vec(&serde_json::json!({
                "Version": 2, "Restore": false, "Time":"20261217_100000", "Changes":rows
            }))
            .unwrap(),
        )
    };
    assert!(decode(&rows).is_err());
    rows.push(serde_json::json!({"Id":"HideFileExt", "Before":{"Kind":"REG_DWORD","Data":"1"}, "After":{"Kind":"REG_DWORD","Data":"0"}}));
    let journal = decode(&rows).unwrap();
    assert_eq!(journal.changes.len(), 1);
    let mut f = Fake::default();
    f.data.insert("HideFileExt", Value::dword(0));
    let plan = Plan::restore(&snapshot(&f), &journal).unwrap();
    assert!(execute(&mut f, &mut Store::default(), &plan, false).success);
    assert_eq!(f.ops, ["HideFileExt"]);
    rows[0]["Id"] = serde_json::json!("OtherValue");
    assert!(decode(&rows).is_err());
}
