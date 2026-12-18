//! The file sits beside the portable EXE. Never look in the working directory.
use crate::system::local_path;
use dahagorae_core::catalog::{CATALOG, Catalog, MAX_CUSTOM_BYTES};
use std::{fs::File, io::Read, path::Path};

const FILE: &str = "catalog.custom.json";
const READ_ERROR: &str = "추가 목록을 읽을 수 없어 기본 목록만 사용합니다.";

pub fn load() -> Result<Catalog, &'static str> {
    let exe = std::env::current_exe().map_err(|_| READ_ERROR)?;
    read(&exe.with_file_name(FILE))
}

fn read(path: &Path) -> Result<Catalog, &'static str> {
    if !local_path(path) {
        return Err(READ_ERROR);
    }
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(CATALOG.clone()),
        Err(_) => return Err(READ_ERROR),
    };
    if !file.metadata().map_err(|_| READ_ERROR)?.is_file() {
        return Err(READ_ERROR);
    }
    let mut data = vec![];
    file.take(MAX_CUSTOM_BYTES as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|_| READ_ERROR)?;
    CATALOG.merged(&data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn missing_bad_and_changed_sidecars_do_not_override_the_active_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        assert_eq!(read(&path).unwrap().len(), CATALOG.len());
        fs::write(&path, br#"[{"id":"Example.Reader"}]"#).unwrap();
        let active = read(&path).unwrap();
        fs::write(&path, b"{invalid").unwrap();
        assert!(read(&path).is_err());
        assert!(active.lookup("Example.Reader").is_some());
        fs::write(&path, vec![b' '; MAX_CUSTOM_BYTES + 1]).unwrap();
        assert!(read(&path).is_err());
    }
}
