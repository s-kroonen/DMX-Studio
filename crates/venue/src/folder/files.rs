//! Reading and writing single files: size limit, JSON layout, checksums.

use std::fmt::Write as _;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};

use super::MAX_FILE_BYTES;

/// Why a file could not be read.
#[derive(Debug)]
pub(crate) enum ReadError {
    /// It does not exist.
    Missing,
    /// It is larger than the limit.
    TooLarge,
    /// The system refused.
    Io(String),
}

/// Reads at most [`MAX_FILE_BYTES`]; a larger file is refused before parsing (FR-014). Only a
/// regular file is opened: a folder, link, pipe or device in its place is refused before the
/// open, since opening a pipe or device can block or reach hardware.
pub(crate) fn read_limited(path: &Path) -> Result<Vec<u8>, ReadError> {
    let io = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => ReadError::Missing,
        _ => ReadError::Io(e.to_string()),
    };
    if !std::fs::symlink_metadata(path).map_err(io)?.is_file() {
        return Err(ReadError::Io(
            "not a regular file (a folder, link or device)".to_owned(),
        ));
    }
    let file = File::open(path).map_err(io)?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| ReadError::Io(e.to_string()))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(ReadError::TooLarge);
    }
    Ok(bytes)
}

/// Reads a file the master file lists, by its path inside the folder. Every folder on the way
/// must be a real folder, not a link, so a listed path never leads outside the venue folder
/// (FR-020).
pub(crate) fn read_in_folder(folder: &Path, relative: &str) -> Result<Vec<u8>, ReadError> {
    let mut path = folder.to_path_buf();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        path.push(part);
        if parts.peek().is_some() {
            match std::fs::symlink_metadata(&path) {
                Ok(m) if m.is_dir() => {}
                Ok(_) => {
                    return Err(ReadError::Io(format!(
                        "{part} is a link or a file, not a folder"
                    )));
                }
                Err(_) => return Err(ReadError::Missing),
            }
        }
    }
    read_limited(&path)
}

/// UTF-8 JSON indented with two spaces, LF line endings, a newline at the end.
pub(crate) fn to_json<T: Serialize>(value: &T) -> Result<Vec<u8>, serde_json::Error> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// SHA-256 of the bytes as lower-case hex.
pub(crate) fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// Writes the bytes and flushes them to disk before returning.
pub(crate) fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_layout_is_two_spaces_lf_and_final_newline() {
        let bytes = to_json(&serde_json::json!({"a": [1, 2]})).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        assert_eq!(text, "{\n  \"a\": [\n    1,\n    2\n  ]\n}\n");
        assert!(!text.contains('\r'));
    }

    #[test]
    fn sha256_of_empty_input() {
        assert_eq!(
            sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn missing_file_is_reported_as_missing() {
        let path = std::env::temp_dir().join("venue-files-test-does-not-exist.json");
        assert!(matches!(read_limited(&path), Err(ReadError::Missing)));
    }

    #[test]
    fn safety_a_folder_in_place_of_a_file_is_not_read() {
        let path = std::env::temp_dir().join(format!(
            "venue-files-test-folder-{}.json",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        let result = read_limited(&path);
        let _ = std::fs::remove_dir(&path);
        assert!(
            matches!(&result, Err(ReadError::Io(m)) if m.contains("not a regular file")),
            "{result:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn safety_a_linked_profiles_folder_is_not_followed() {
        let dir = std::env::temp_dir().join(format!("venue-files-link-{}", std::process::id()));
        let outside = dir.join("outside");
        let folder = dir.join("venue");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(outside.join("p.json"), "{}").unwrap();
        std::os::unix::fs::symlink(&outside, folder.join("profiles")).unwrap();
        let result = read_in_folder(&folder, "profiles/p.json");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            matches!(&result, Err(ReadError::Io(m)) if m.contains("link")),
            "{result:?}"
        );
    }

    #[test]
    fn a_file_in_place_of_the_profiles_folder_is_refused() {
        let dir = std::env::temp_dir().join(format!("venue-files-nodir-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("profiles"), "x").unwrap();
        let result = read_in_folder(&dir, "profiles/p.json");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(&result, Err(ReadError::Io(_))), "{result:?}");
    }
}
