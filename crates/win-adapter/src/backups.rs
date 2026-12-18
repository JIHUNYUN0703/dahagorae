use crate::system::{LEGACY_DATA_DIR, local_dir, local_path, timestamp};
use dahagorae_core::finish::{BackupPort, Journal, MAX_BACKUP, Result, valid_time};
use serde::Serialize;
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Seek, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_OPEN_REPARSE_POINT, FILE_FLAG_WRITE_THROUGH};

const BAD: &str = "백업이 손상됐거나 허용되지 않는 파일입니다.";
const SAVE_ERROR: &str = "백업 파일을 저장하고 검증할 수 없어 설정을 변경하지 않았습니다.";
const EXE: &str = "실행 폴더";
const LOCAL: &str = r"%LocalAppData%\Dahagorae\backups";
const LEGACY: &str = "이전 버전 로컬 백업";

#[derive(Debug, Serialize)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub location: &'static str,
    pub valid: bool,
}

pub struct Backups {
    roots: Vec<(&'static str, PathBuf)>,
}
impl Default for Backups {
    fn default() -> Self {
        let mut roots = Vec::new();
        if let Ok(exe) = std::env::current_exe()
            && let Some(folder) = exe.parent()
        {
            roots.push((EXE, folder.to_path_buf()));
        }
        if let Ok(local) = local_dir() {
            roots.push((LOCAL, local.join(r"Dahagorae\backups")));
            roots.push((LEGACY, local.join(LEGACY_DATA_DIR).join("backups")));
        }
        Self { roots }
    }
}
fn filename_time(name: &str) -> Option<&str> {
    let stem = name.strip_prefix("backup_")?.strip_suffix(".json")?;
    let (time, suffix) = stem.split_at_checked(15)?;
    if !valid_time(time) {
        return None;
    }
    if !suffix.is_empty() {
        let n = suffix.strip_prefix('_')?;
        if n.is_empty() || n.len() > 3 || !n.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
    }
    Some(time)
}
fn bounded_read(file: &mut File) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    file.take(MAX_BACKUP as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| BAD)?;
    if bytes.len() > MAX_BACKUP {
        return Err(BAD);
    }
    Ok(bytes)
}
fn read_journal(root: &Path, name: &str) -> Result<Journal> {
    let time = filename_time(name).ok_or(BAD)?;
    let path = root.join(name);
    if !local_path(&path) {
        return Err(BAD);
    }
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(&path)
        .map_err(|_| BAD)?;
    let journal = Journal::decode(&bounded_read(&mut file)?)?;
    if journal.time != time {
        return Err(BAD);
    }
    Ok(journal)
}
impl Backups {
    pub fn list(&self) -> Vec<Choice> {
        let mut choices = vec![];
        for (i, (location, root)) in self.roots.iter().enumerate() {
            if !local_path(root) {
                continue;
            }
            let Ok(entries) = fs::read_dir(root) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if filename_time(&name).is_none() || !entry.file_type().is_ok_and(|t| t.is_file()) {
                    continue;
                }
                let valid = read_journal(root, &name).is_ok();
                choices.push(Choice {
                    id: format!("{i}/{name}"),
                    name,
                    location,
                    valid,
                });
            }
        }
        choices.sort_unstable_by(|a, b| b.name.cmp(&a.name));
        choices
    }
    pub fn load(&self, id: &str) -> Result<Journal> {
        let (i, name) = id.split_once('/').ok_or(BAD)?;
        let index = i.parse::<usize>().map_err(|_| BAD)?;
        let (_, root) = self.roots.get(index).ok_or(BAD)?;
        read_journal(root, name)
    }
}
fn save_in(root: &Path, time: &str, bytes: &[u8]) -> Result<String> {
    for number in 0..1000 {
        let name = if number == 0 {
            format!("backup_{time}.json")
        } else {
            format!("backup_{time}_{number}.json")
        };
        let path = root.join(&name);
        let mut file = match OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .share_mode(0)
            .custom_flags(FILE_FLAG_WRITE_THROUGH.0 | FILE_FLAG_OPEN_REPARSE_POINT.0)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(SAVE_ERROR),
        };
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .and_then(|()| file.rewind())
            .map_err(|_| SAVE_ERROR)?;
        if bounded_read(&mut file)? != bytes {
            return Err(SAVE_ERROR);
        }
        drop(file);
        if read_journal(root, &name)? != Journal::decode(bytes)? {
            return Err(SAVE_ERROR);
        }
        return Ok(name);
    }
    Err(SAVE_ERROR)
}
impl BackupPort for Backups {
    fn timestamp(&self) -> String {
        timestamp()
    }
    fn save_verified(&mut self, time: &str, bytes: &[u8]) -> Result<String> {
        if !valid_time(time) || Journal::decode(bytes)?.time != time {
            return Err(BAD);
        }
        for (location, root) in &self.roots {
            if *location == LEGACY || !local_path(root) {
                continue;
            }
            if *location == LOCAL && (fs::create_dir_all(root).is_err() || !local_path(root)) {
                continue;
            }
            if let Ok(name) = save_in(root, time, bytes) {
                return Ok(format!("{location} · {name}"));
            }
        }
        Err(SAVE_ERROR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE:&[u8]=br#"{"Version":2,"Time":"20261217_120000","Restore":false,"Changes":[{"Id":"HideFileExt","Before":{"Kind":"missing","Data":null},"After":{"Kind":"REG_DWORD","Data":"0"}}]}"#;
    #[test]
    fn previous_local_backups_are_read_only() {
        let temp = tempfile::tempdir().unwrap();
        save_in(temp.path(), "20261217_120000", SAMPLE).unwrap();
        let mut backups = Backups {
            roots: vec![(LEGACY, temp.path().to_owned())],
        };
        let entries = backups.list();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            backups.load(&entries[0].id).unwrap(),
            Journal::decode(SAMPLE).unwrap()
        );
        assert!(backups.save_verified("20261217_120000", SAMPLE).is_err());
        assert_eq!(backups.list().len(), 1);
    }

    #[test]
    fn file_roundtrip_collision_fallback_and_tamper() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("test");
        let mut b = Backups {
            roots: vec![(EXE, temp.path().join("not-found")), (LOCAL, root.clone())],
        };
        assert!(
            b.save_verified("20261217_120000", SAMPLE)
                .unwrap()
                .contains(LOCAL)
        );
        assert!(
            b.save_verified("20261217_120000", SAMPLE)
                .unwrap()
                .ends_with("_1.json")
        );
        let list = b.list();
        assert_eq!(list.len(), 2);
        assert_eq!(
            b.load(&list[0].id).unwrap(),
            Journal::decode(SAMPLE).unwrap()
        );
        fs::write(root.join(&list[0].name), b"bad").unwrap();
        assert!(!b.list()[0].valid && b.load(&list[0].id).is_err());
        for name in [
            "0/../x",
            "1/backup_20261217_120000_1.json/../file",
            "0/C:/x",
            "1/backup_20261217_120000_9999.json",
        ] {
            assert!(b.load(name).is_err());
        }
    }
}
