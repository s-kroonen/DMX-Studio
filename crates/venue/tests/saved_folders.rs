//! The venue folders saved on Windows and on Linux (`tests/data/`, from the manual check
//! SC-007) load equal to the import of the v1 file on every system, and a save here writes the
//! same bytes. A change to the file format shows up here: save the folders again with the
//! "SC-007 save" run configurations on both systems.
#![cfg(test)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use venue::{import_v1, load, save};

fn data(system: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(system)
        .join("papa-kamer")
}

/// Every file of a venue folder, by its path inside the folder.
fn files(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found = Vec::new();
    for (dir, prefix) in [
        (folder.to_path_buf(), ""),
        (folder.join("profiles"), "profiles/"),
    ] {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                let name = format!("{prefix}{}", entry.file_name().to_str().unwrap());
                found.push((name, fs::read(entry.path()).unwrap()));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn folders_saved_on_windows_and_linux_load_equal_to_the_import() {
    let (imported, _) = import_v1(&common::v1_file()).unwrap();
    for system in ["saved-on-windows", "saved-on-linux"] {
        let venue = load(&data(system)).unwrap();
        assert_eq!(venue, imported, "{system}");
        assert_eq!(venue.problems(), imported.problems(), "{system}");
    }
}

#[test]
fn a_save_here_writes_the_same_bytes_as_on_windows_and_linux() {
    let (imported, _) = import_v1(&common::v1_file()).unwrap();
    let folder = common::scratch("same-bytes").join("papa-kamer");
    save(&imported, &folder).unwrap();
    let here = files(&folder);
    for system in ["saved-on-windows", "saved-on-linux"] {
        assert_eq!(files(&data(system)), here, "{system}");
    }
}
