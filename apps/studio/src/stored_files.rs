//! Reading and writing the app's own files in the settings folder (`layout.json`; data-model.md
//! "Layout"): reads stop past a size limit, writes go through a temporary file and a rename.

use std::io::{self, Read as _, Write as _};
use std::path::Path;

/// The bytes of `path`, at most `limit + 1` of them, so the reader sees a file over the limit
/// without loading all of it. `None` when the file is missing or does not read.
pub fn read_limited(path: &Path, limit: usize) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(u64::try_from(limit).ok()?.saturating_add(1))
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

/// Replaces `path` with `bytes`: written to `<name>.tmp` beside it, flushed to disk, then
/// renamed over `path`, so a stopped write leaves the earlier file.
pub fn write_replacing(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?
        .to_os_string();
    name.push(".tmp");
    let temporary = path.with_file_name(name);
    let mut file = std::fs::File::create(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::{read_limited, write_replacing};

    #[test]
    fn missing_file_reads_as_none() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(read_limited(&folder.path().join("layout.json"), 10), None);
    }

    #[test]
    fn read_stops_one_byte_past_the_limit() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("layout.json");
        std::fs::write(&path, vec![b'x'; 100]).unwrap();
        assert_eq!(read_limited(&path, 10).map(|bytes| bytes.len()), Some(11));
        assert_eq!(read_limited(&path, 100).map(|bytes| bytes.len()), Some(100));
    }

    #[test]
    fn write_replaces_the_file_and_leaves_no_temporary() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("layout.json");
        std::fs::write(&path, b"old").unwrap();
        write_replacing(&path, b"new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        let names: Vec<_> = std::fs::read_dir(folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["layout.json"]);
    }

    #[test]
    fn failed_write_keeps_the_earlier_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("layout.json");
        std::fs::write(&path, b"old").unwrap();
        // A folder in the place of the temporary file stops the write before the rename.
        std::fs::create_dir(folder.path().join("layout.json.tmp")).unwrap();
        assert!(write_replacing(&path, b"new").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
    }
}
