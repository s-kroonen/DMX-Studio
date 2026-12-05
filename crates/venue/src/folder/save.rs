//! Safe save of a venue folder: write a complete copy, then swap folders (research R-2).

use std::fs;
use std::path::{Path, PathBuf};

use super::files::{sha256, to_json, write_synced};
use super::master::{Entry, FileKind, MASTER, Master};
use super::{FORMAT_VERSION, SaveError};
use crate::Venue;

/// Where a save stops early. Tests use it to stand for a crash or a power cut at that step.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// After the complete new copy is written to `<name>.saving`.
    AfterWritingCopy,
    /// After the current folder is renamed to `<name>.previous`.
    AfterMovingPrevious,
    /// After the new copy took the folder's name, before `.previous` is removed.
    BeforeCleanup,
    /// Run every step.
    Never,
}

/// Saves the venue into `folder`. On any failure the previous save stays loadable (FR-015).
pub fn save(venue: &Venue, folder: &Path) -> Result<(), SaveError> {
    save_until(venue, folder, Stop::Never)
}

/// [`save`] that stops after the given step.
#[doc(hidden)]
pub fn save_until(venue: &Venue, folder: &Path, stop: Stop) -> Result<(), SaveError> {
    let (saving, previous) = siblings(folder).ok_or_else(|| SaveError {
        step: "prepare",
        path: folder.display().to_string(),
        message: "the folder has no name".into(),
    })?;
    let fail = |step: &'static str, path: &Path| {
        let path = path.display().to_string();
        move |e: std::io::Error| SaveError {
            step,
            path,
            message: e.to_string(),
        }
    };
    if saving.exists() {
        remove_any(&saving).map_err(fail("prepare", &saving))?;
    }
    if let Err(error) = write_copy(venue, &saving) {
        let _ = remove_any(&saving);
        return Err(error);
    }
    if stop == Stop::AfterWritingCopy {
        return Ok(());
    }
    if folder.exists() {
        if previous.exists() {
            remove_any(&previous).map_err(fail("prepare", &previous))?;
        }
        fs::rename(folder, &previous).map_err(fail("swap", folder))?;
    }
    if stop == Stop::AfterMovingPrevious {
        return Ok(());
    }
    fs::rename(&saving, folder).map_err(fail("swap", &saving))?;
    sync_parent(folder);
    if stop == Stop::BeforeCleanup {
        return Ok(());
    }
    if previous.exists() {
        remove_any(&previous).map_err(fail("clean up", &previous))?;
    }
    Ok(())
}

/// Removes a leftover `.saving` or `.previous`, whether a folder or a stray file.
pub(crate) fn remove_any(path: &Path) -> std::io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// The `.saving` and `.previous` folders next to the venue folder.
pub(crate) fn siblings(folder: &Path) -> Option<(PathBuf, PathBuf)> {
    let name = folder.file_name()?.to_str()?;
    Some((
        folder.with_file_name(format!("{name}.saving")),
        folder.with_file_name(format!("{name}.previous")),
    ))
}

fn write_copy(venue: &Venue, target: &Path) -> Result<(), SaveError> {
    let io = |step: &'static str, path: &Path, e: std::io::Error| SaveError {
        step,
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let profiles_dir = target.join("profiles");
    fs::create_dir_all(&profiles_dir).map_err(|e| io("write", &profiles_dir, e))?;
    let parts = venue.parts();
    let mut files: Vec<(String, FileKind, Vec<u8>)> = Vec::new();
    let mut add = |path: String, kind: FileKind, json: Result<Vec<u8>, serde_json::Error>| {
        json.map(|bytes| files.push((path, kind, bytes)))
    };
    let encoded = (|| -> Result<(), serde_json::Error> {
        if let Some(room) = &parts.room {
            add("room.json".into(), FileKind::Room, to_json(room))?;
        }
        add(
            "fixtures.json".into(),
            FileKind::Fixtures,
            to_json(&parts.fixtures),
        )?;
        add(
            "groups.json".into(),
            FileKind::Groups,
            to_json(&parts.groups),
        )?;
        if let Some(zones) = &parts.zones {
            add("zones.json".into(), FileKind::Zones, to_json(zones))?;
        }
        for profile in &parts.profiles {
            let path = format!("profiles/{}", profile.id.file_name());
            add(path, FileKind::Profile, to_json(profile))?;
        }
        Ok(())
    })();
    encoded.map_err(|e| SaveError {
        step: "write",
        path: target.display().to_string(),
        message: e.to_string(),
    })?;
    let mut entries = Vec::new();
    for (path, kind, bytes) in &files {
        let full = target.join(path);
        write_synced(&full, bytes).map_err(|e| io("write", &full, e))?;
        entries.push(Entry {
            path: path.clone(),
            kind: *kind,
            sha256: sha256(bytes),
        });
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let master = Master {
        format_version: FORMAT_VERSION,
        id: parts.id.clone(),
        name: parts.name.clone(),
        files: entries,
    };
    let master_path = target.join(MASTER);
    let bytes = to_json(&master).map_err(|e| SaveError {
        step: "write",
        path: master_path.display().to_string(),
        message: e.to_string(),
    })?;
    write_synced(&master_path, &bytes).map_err(|e| io("flush", &master_path, e))
}

/// Flushes the renamed folder entry on systems that allow it; Windows has no folder handle
/// to flush.
fn sync_parent(folder: &Path) {
    #[cfg(unix)]
    if let Some(parent) = folder.parent() {
        if let Ok(dir) = fs::File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    #[cfg(not(unix))]
    let _ = folder;
}
