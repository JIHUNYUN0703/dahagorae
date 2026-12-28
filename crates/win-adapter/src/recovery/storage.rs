//! The empty lock file also distinguishes first use from a lost journal.
//! It is never replaced. A waiter retains the exclusive lock after a timeout.
use super::{BUSY, ERROR, Entry, Report};
use crate::system::local_path;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const LIMIT: u64 = 256 * 1024;
pub(super) const NAME: &str = "pending.json";
const LOCK: &str = "pending.lock";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    schema: u32,
    entries: Vec<Entry>,
    checksum: String,
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn checksum(entries: &[Entry]) -> Result<String, &'static str> {
    Ok(digest(&serde_json::to_vec(entries).map_err(|_| ERROR)?))
}

pub(super) struct Locked {
    _lock: File,
    path: PathBuf,
    pub entries: Vec<Entry>,
    pub reset: bool,
    retry_callback: bool,
}

fn damaged(token: String) -> Report {
    Report {
        error: Some(
            "설치 보류 기록이 없거나 형식이 올바르지 않습니다. 설치 창과 설치된 앱을 확인한 뒤 기록을 재설정하세요.",
        ),
        reset_token: Some(token),
        ..Report::default()
    }
}

impl Locked {
    pub fn open(dir: &Path, create: bool, reset: Option<&str>) -> Result<Option<Self>, Report> {
        let lock = dir.join(LOCK);
        let path = dir.join(NAME);
        if !local_path(&lock) || !local_path(&path) {
            return Err(ERROR.into());
        }
        let fresh =
            !lock.try_exists().map_err(|_| ERROR)? && !path.try_exists().map_err(|_| ERROR)?;
        if fresh && !create {
            return Ok(None);
        }
        if fresh {
            fs::create_dir_all(dir).map_err(|_| ERROR)?;
        }
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .create_new(fresh)
            .open(lock)
            .map_err(|_| ERROR)?;
        file.try_lock().map_err(|_| BUSY)?;
        let mut store = Self {
            _lock: file,
            path,
            entries: Vec::new(),
            reset: false,
            retry_callback: false,
        };
        if fresh {
            return Ok(Some(store));
        }
        let mut bytes = Vec::new();
        let token = match File::open(&store.path) {
            Ok(file) => {
                file.take(LIMIT + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|_| ERROR)?;
                if bytes.len() as u64 <= LIMIT
                    && let Ok(data) = serde_json::from_slice::<Journal>(&bytes)
                    && data.schema == 1
                    && data.entries.len() <= 256
                    && data.entries.iter().enumerate().all(|(i, e)| {
                        e.valid()
                            && !data.entries[..i].iter().any(|old| {
                                old.id.eq_ignore_ascii_case(&e.id) || old.attempt == e.attempt
                            })
                    })
                    && checksum(&data.entries)? == data.checksum
                {
                    store.entries = data.entries;
                    return Ok(Some(store));
                }
                digest(&bytes)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => "missing".to_owned(),
            Err(_) => return Err(ERROR.into()),
        };
        if reset != Some(&token) {
            return Err(damaged(token));
        }
        // Reset only the exact damaged file the user reviewed. A valid or
        // concurrently replaced file never reaches this branch.
        store.save()?;
        store.reset = true;
        Ok(Some(store))
    }

    // A detached waiter can be the last owner after the UI timed out. There
    // may be no finish() left to flush a transiently failed callback.
    pub fn save_callback(&mut self) {
        self.retry_callback = self.save().is_err();
    }

    pub fn save(&mut self) -> Result<(), &'static str> {
        // A later explicit write supersedes the callback. Never retry an
        // unrelated mutation (notably a failed removal or manual release).
        self.retry_callback = false;
        let data = Journal {
            schema: 1,
            checksum: checksum(&self.entries)?,
            entries: self.entries.clone(),
        };
        let bytes = serde_json::to_vec(&data).map_err(|_| ERROR)?;
        if bytes.len() as u64 > LIMIT
            || data.entries.len() > 256
            || data.entries.iter().any(|e| !e.valid())
        {
            return Err(ERROR);
        }
        let mut file =
            NamedTempFile::new_in(self.path.parent().ok_or(ERROR)?).map_err(|_| ERROR)?;
        file.write_all(&bytes).map_err(|_| ERROR)?;
        file.as_file().sync_all().map_err(|_| ERROR)?;
        file.persist(&self.path).map_err(|_| ERROR)?;
        Ok(())
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        if self.retry_callback {
            // One last attempt under the same exclusive lock. If it also
            // fails the previous durable Starting/Running entry still blocks.
            let _ = self.save();
        }
    }
}
