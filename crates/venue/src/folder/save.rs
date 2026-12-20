//! Safe save of a venue folder: write a complete copy, then swap folders (research R-2).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::files::{read_limited, sha256, to_json, write_synced};
use super::load::{extra_files, needs_backup};
use super::master::{Entry, FileKind, MASTER, MAX_FILES, Master, parse};
use super::{FORMAT_VERSION, MAX_FILE_BYTES, SaveError};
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
    /// A write error after the first file of the copy, as on a full disk.
    FailWriting,
    /// A rename error after the current folder became `.previous`, as when a file in the new copy
    /// is held open.
    FailSwapping,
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
    let files = encode(venue).map_err(|message| SaveError {
        step: "check",
        path: folder.display().to_string(),
        message: format!("{message}; nothing was changed"),
    })?;
    check_targets(folder, &saving, &previous)?;
    if exists(&saving) {
        fs::remove_dir_all(&saving).map_err(fail("prepare", &saving))?;
    }
    if let Err(error) = write_copy(&files, venue, &saving, stop == Stop::FailWriting) {
        let _ = fs::remove_dir_all(&saving);
        return Err(error);
    }
    sync_dir(&saving.join("profiles"));
    sync_dir(&saving);
    if stop == Stop::AfterWritingCopy {
        return Ok(());
    }
    if is_empty_dir(folder) {
        // Nothing to keep: an empty folder kept as `.previous` would not count as a venue copy.
        fs::remove_dir(folder).map_err(fail("prepare", folder))?;
    }
    if exists(folder) {
        if exists(&previous) {
            retire_copy(&previous, folder).map_err(fail("prepare", &previous))?;
        }
        fs::rename(folder, &previous).map_err(fail("swap", folder))?;
    }
    if stop == Stop::AfterMovingPrevious {
        return Ok(());
    }
    if stop == Stop::FailSwapping {
        return Err(fail("swap", &saving)(std::io::Error::other(
            "stopped for a test",
        )));
    }
    fs::rename(&saving, folder).map_err(fail("swap", &saving))?;
    sync_parent(folder);
    if stop == Stop::BeforeCleanup {
        return Ok(());
    }
    if exists(&previous) {
        retire_copy(&previous, folder).map_err(fail("clean up", &previous))?;
    }
    Ok(())
}

/// The names a save writes at the top of a venue folder; `profiles/` holds the rest.
const VENUE_FILES: [&str; 5] = [
    MASTER,
    "room.json",
    "fixtures.json",
    "groups.json",
    "zones.json",
];

/// Removes an earlier venue copy, or keeps it as `<name>.backup-<seconds>` when it holds a file
/// that does not read or that changed outside the studio; gives the backup's path when it keeps
/// one.
pub(crate) fn retire_copy(copy: &Path, folder: &Path) -> std::io::Result<Option<PathBuf>> {
    if needs_backup(copy) {
        let backup = backup_name(folder);
        fs::rename(copy, &backup)?;
        sync_parent(folder);
        return Ok(Some(backup));
    }
    remove_venue_copy(copy).map(|()| None)
}

/// `<name>.backup-<seconds since 1970>`, with `-2`, `-3` … when that name exists. Save and load
/// never remove a backup.
fn backup_name(folder: &Path) -> PathBuf {
    let name = folder
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("venue");
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let base = format!("{name}.backup-{seconds}");
    let mut path = folder.with_file_name(&base);
    let mut n = 2u32;
    while exists(&path) {
        path = folder.with_file_name(format!("{base}-{n}"));
        n = n.saturating_add(1);
    }
    path
}

/// Removes a venue copy with `venue.json` last, so a removal that stops part-way leaves a folder
/// that still counts as a venue copy and is removed on the next try.
fn remove_venue_copy(path: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_name() == MASTER {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    let master = path.join(MASTER);
    if exists(&master) {
        fs::remove_file(master)?;
    }
    fs::remove_dir(path)
}

/// True for a folder with nothing in it (not a link).
fn is_empty_dir(path: &Path) -> bool {
    is_dir(path) && all_entries(path, |_, _| false)
}

/// True when something, of any kind, has this name. Links are not followed.
pub(crate) fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn is_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// True when every entry of the folder passes `ok`; false when it cannot be read.
fn all_entries(dir: &Path, ok: impl Fn(&str, fs::FileType) -> bool) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.into_iter().all(|entry| {
        entry
            .ok()
            .and_then(|e| Some((e.file_name().into_string().ok()?, e.file_type().ok()?)))
            .is_some_and(|(name, kind)| ok(&name, kind))
    })
}

/// True for a folder that holds only what a save writes: the venue files and `profiles/` with
/// JSON files. A copy cut short holds no `venue.json` yet and still counts.
pub(crate) fn holds_only_venue_files(path: &Path) -> bool {
    let profile = |name: &str, kind: fs::FileType| kind.is_file() && name.ends_with(".json");
    is_dir(path)
        && all_entries(path, |name, kind| {
            (kind.is_file() && VENUE_FILES.contains(&name))
                || (kind.is_dir() && name == "profiles" && all_entries(&path.join(name), profile))
        })
}

/// True for a folder with a `venue.json` file and nothing a save would not write.
pub(crate) fn is_venue_folder(path: &Path) -> bool {
    fs::symlink_metadata(path.join(MASTER)).is_ok_and(|m| m.is_file())
        && holds_only_venue_files(path)
}

/// Refuses a save that would delete something other than a venue: the folder must be empty, or
/// a venue folder whose `venue.json` lists every file in it; a leftover `.saving` must hold only
/// venue files, and a leftover `.previous` must be a venue folder. Nothing is changed when it
/// refuses.
fn check_targets(folder: &Path, saving: &Path, previous: &Path) -> Result<(), SaveError> {
    let refuse = |path: &Path, message: String| SaveError {
        step: "check",
        path: path.display().to_string(),
        message,
    };
    if exists(folder) && !is_empty_dir(folder) {
        if !is_venue_folder(folder) {
            return Err(refuse(
                folder,
                "not a venue folder and not empty; nothing was changed".into(),
            ));
        }
        let unlisted = unlisted_files(folder).ok_or_else(|| {
            refuse(
                folder,
                "venue.json cannot be read; nothing was changed".into(),
            )
        })?;
        if !unlisted.is_empty() {
            return Err(refuse(
                folder,
                format!(
                    "holds files venue.json does not list ({}); nothing was changed",
                    unlisted.join(", ")
                ),
            ));
        }
    }
    if exists(saving) && !holds_only_venue_files(saving) {
        return Err(refuse(
            saving,
            "holds files that are not part of a venue; nothing was changed".into(),
        ));
    }
    if exists(previous) && !is_venue_folder(previous) {
        return Err(refuse(
            previous,
            "is not a copy of a venue; nothing was changed".into(),
        ));
    }
    Ok(())
}

/// Files in a venue folder that its `venue.json` does not list; `None` when `venue.json` cannot
/// be read.
fn unlisted_files(folder: &Path) -> Option<Vec<String>> {
    let bytes = read_limited(&folder.join(MASTER)).ok()?;
    let master = parse(&bytes).ok()?;
    let listed: BTreeSet<&str> = master.files.iter().map(|e| e.path.as_str()).collect();
    Some(extra_files(folder, &listed))
}

/// The `.saving` and `.previous` folders next to the venue folder.
pub(crate) fn siblings(folder: &Path) -> Option<(PathBuf, PathBuf)> {
    let name = folder.file_name()?.to_str()?;
    Some((
        folder.with_file_name(format!("{name}.saving")),
        folder.with_file_name(format!("{name}.previous")),
    ))
}

/// One file of the venue folder: its path inside the folder, its kind and its bytes.
type Encoded = (String, FileKind, Vec<u8>);

/// JSON of one file, within the read limit and read back at once: a value that does not survive
/// the trip (a number that is not finite becomes `null`, which does not read) refuses the save
/// instead of losing the file on the next load.
fn checked<T: Serialize + DeserializeOwned>(path: &str, value: &T) -> Result<Vec<u8>, String> {
    let bytes = to_json(value).map_err(|e| format!("{path}: {e}"))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(format!(
            "{path} would be {} bytes; a load reads at most {MAX_FILE_BYTES}",
            bytes.len()
        ));
    }
    serde_json::from_slice::<T>(&bytes).map_err(|_| {
        format!("{path} holds a value that does not save (a number that is not finite)")
    })?;
    Ok(bytes)
}

/// Every file of the venue folder, encoded and checked; nothing is written yet.
fn encode(venue: &Venue) -> Result<Vec<Encoded>, String> {
    let parts = venue.parts();
    let mut files: Vec<Encoded> = Vec::new();
    if let Some(room) = &parts.room {
        files.push((
            "room.json".into(),
            FileKind::Room,
            checked("room.json", room)?,
        ));
    }
    files.push((
        "fixtures.json".into(),
        FileKind::Fixtures,
        checked("fixtures.json", &parts.fixtures)?,
    ));
    files.push((
        "groups.json".into(),
        FileKind::Groups,
        checked("groups.json", &parts.groups)?,
    ));
    if let Some(zones) = &parts.zones {
        files.push((
            "zones.json".into(),
            FileKind::Zones,
            checked("zones.json", zones)?,
        ));
    }
    if files.len() + parts.profiles.len() > MAX_FILES {
        return Err(format!(
            "{} profiles; venue.json lists at most {MAX_FILES} files",
            parts.profiles.len()
        ));
    }
    let mut seen = BTreeSet::new();
    for profile in &parts.profiles {
        if !seen.insert(&profile.id) {
            return Err(format!(
                "profile {} is listed twice; two profiles cannot share one file",
                profile.id
            ));
        }
        let path = format!("profiles/{}", profile.id.file_name());
        let bytes = checked(&path, profile)?;
        files.push((path, FileKind::Profile, bytes));
    }
    Ok(files)
}

fn write_copy(
    files: &[Encoded],
    venue: &Venue,
    target: &Path,
    fail_after_one: bool,
) -> Result<(), SaveError> {
    let io = |step: &'static str, path: &Path, e: std::io::Error| SaveError {
        step,
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let profiles_dir = target.join("profiles");
    fs::create_dir_all(&profiles_dir).map_err(|e| io("write", &profiles_dir, e))?;
    let parts = venue.parts();
    let mut entries = Vec::new();
    for (path, kind, bytes) in files {
        let full = target.join(path);
        if fail_after_one && !entries.is_empty() {
            return Err(io(
                "write",
                &full,
                std::io::Error::other("stopped for a test"),
            ));
        }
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
        safety: parts.safety,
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
    if let Some(parent) = folder.parent() {
        sync_dir(parent);
    }
}

/// Flushes a folder's list of entries, so files created in it survive a power cut (Unix only).
fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(handle) = fs::File::open(dir) {
        let _ = handle.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}
