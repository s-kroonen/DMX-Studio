//! Loading a venue folder: recovery of a stopped save, the master file, every file checked.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;

use super::files::{ReadError, read_in_folder, read_limited, sha256};
use super::master::{self, FileKind, MASTER};
use super::save::{exists, holds_only_venue_files, is_venue_folder, retire_copy, siblings};
use super::{MAX_FILE_BYTES, Refused};
use crate::{Item, Problem, Venue, VenueParts};

/// Loads the venue folder. Refused only when it cannot be read as a venue at all; every
/// other fault loads, listed in [`Venue::problems`] (FR-011).
pub fn load(folder: &Path) -> Result<Venue, Refused> {
    let mut problems = Vec::new();
    recover(folder, &mut problems)?;
    let master_path = folder.join(MASTER);
    let bytes = read_limited(&master_path).map_err(|e| match e {
        ReadError::Missing => Refused::NoMasterFile {
            folder: folder.display().to_string(),
        },
        ReadError::TooLarge => Refused::TooLarge {
            file: MASTER.into(),
            limit: MAX_FILE_BYTES,
        },
        ReadError::Io(message) => Refused::Io {
            file: MASTER.into(),
            message,
        },
    })?;
    let master = master::parse(&bytes)?;

    let mut parts = VenueParts {
        id: master.id.clone(),
        name: master.name.clone(),
        profiles: Vec::new(),
        fixtures: Vec::new(),
        groups: Vec::new(),
        room: None,
        zones: None,
        safety: master.safety,
    };
    let mut seen_kinds = BTreeSet::new();
    for entry in &master.files {
        seen_kinds.insert(entry.kind);
        let file_problem = |reason: String| {
            Problem::error(
                Item::File(entry.path.clone()),
                format!("{reason}; {}", entry.kind.effect()),
            )
            .in_file(entry.path.clone())
        };
        let bytes = match read_in_folder(folder, &entry.path) {
            Ok(bytes) => bytes,
            Err(ReadError::Missing) => {
                problems.push(file_problem("listed in venue.json but missing".into()));
                continue;
            }
            Err(ReadError::TooLarge) => {
                problems.push(file_problem(format!("larger than {MAX_FILE_BYTES} bytes")));
                continue;
            }
            Err(ReadError::Io(message)) => {
                problems.push(file_problem(message));
                continue;
            }
        };
        if sha256(&bytes) != entry.sha256 {
            problems.push(
                Problem::warning(
                    Item::File(entry.path.clone()),
                    "changed outside the studio since the last save; checked like any other file",
                )
                .in_file(entry.path.clone()),
            );
        }
        if let Err(reason) = read_into(&mut parts, entry.kind, &bytes) {
            problems.push(file_problem(format!("cannot be read: {reason}")));
        }
    }
    for kind in [
        FileKind::Room,
        FileKind::Fixtures,
        FileKind::Groups,
        FileKind::Zones,
    ] {
        if !seen_kinds.contains(&kind) {
            problems.push(Problem::error(
                Item::File(MASTER.into()),
                format!("venue.json lists no {kind:?} file; {}", kind.effect()).to_lowercase(),
            ));
        }
    }
    let listed: BTreeSet<&str> = master.files.iter().map(|e| e.path.as_str()).collect();
    find_extra_files(folder, &listed, &mut problems);
    Ok(Venue::build_with(parts, problems))
}

/// True when a venue copy holds content a save could change or lose: `venue.json` that does not
/// read, or a listed file that does not read or that changed outside the studio (its checksum
/// differs from `venue.json`). Such a copy is kept as a backup, never removed, so a file broken
/// or edited by hand keeps its content, such as a zone rule the save replaces with `both`
/// (owner decisions of 2026-12-06 and 2026-12-07).
pub(crate) fn needs_backup(copy: &Path) -> bool {
    let Ok(bytes) = read_limited(&copy.join(MASTER)) else {
        return true;
    };
    let Ok(master) = master::parse(&bytes) else {
        return true;
    };
    let mut scratch = VenueParts {
        id: master.id.clone(),
        name: master.name.clone(),
        profiles: Vec::new(),
        fixtures: Vec::new(),
        groups: Vec::new(),
        room: None,
        zones: None,
        safety: master.safety,
    };
    master
        .files
        .iter()
        .any(|entry| match read_in_folder(copy, &entry.path) {
            Ok(bytes) => {
                sha256(&bytes) != entry.sha256
                    || read_into(&mut scratch, entry.kind, &bytes).is_err()
            }
            Err(ReadError::Missing) => false,
            Err(_) => true,
        })
}

fn parse<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    serde_json::from_slice(bytes).map_err(|e| e.to_string())
}

fn read_into(parts: &mut VenueParts, kind: FileKind, bytes: &[u8]) -> Result<(), String> {
    match kind {
        FileKind::Room => parts.room = Some(parse(bytes)?),
        FileKind::Zones => parts.zones = Some(parse(bytes)?),
        FileKind::Fixtures => parts.fixtures = parse(bytes)?,
        FileKind::Groups => parts.groups = parse(bytes)?,
        FileKind::Profile => parts.profiles.push(parse(bytes)?),
    }
    Ok(())
}

/// Undoes or finishes a save that stopped half way (research R-2).
fn recover(folder: &Path, problems: &mut Vec<Problem>) -> Result<(), Refused> {
    let Some((saving, previous)) = siblings(folder) else {
        return Err(Refused::Io {
            file: folder.display().to_string(),
            message: "no folder name".into(),
        });
    };
    let io = |path: &Path| {
        let file = path.display().to_string();
        move |e: std::io::Error| Refused::Io {
            file,
            message: e.to_string(),
        }
    };
    let mut note = |reason: String| problems.push(Problem::warning(Item::Venue, reason));
    if !exists(folder) && is_venue_folder(&previous) {
        fs::rename(&previous, folder).map_err(io(&previous))?;
        note("a save stopped half way; the earlier save is loaded".into());
    }
    for (leftover, removed) in [
        (
            &saving,
            "an unfinished save was removed; the last complete save is loaded",
        ),
        (
            &previous,
            "a save finished without removing the earlier copy; the copy was removed",
        ),
    ] {
        if !exists(leftover) {
            continue;
        }
        let ours = if leftover == &previous {
            is_venue_folder(leftover)
        } else {
            holds_only_venue_files(leftover)
        };
        if ours {
            // A leftover that cannot be removed does not stop the venue from loading.
            let removal = if leftover == &previous {
                retire_copy(leftover, folder)
            } else {
                fs::remove_dir_all(leftover).map(|()| None)
            };
            match removal {
                Ok(None) => note(removed.into()),
                Ok(Some(backup)) => note(format!(
                    "the earlier copy holds a file that does not read; kept as {}",
                    backup.display()
                )),
                Err(e) => note(format!(
                    "{} cannot be removed ({e}); left in place",
                    leftover.display()
                )),
            }
        } else {
            note(format!(
                "{} holds files that are not part of a venue; left alone",
                leftover.display()
            ));
        }
    }
    Ok(())
}

/// Files in the folder that venue.json does not list are not read (FR-020).
fn find_extra_files(folder: &Path, listed: &BTreeSet<&str>, problems: &mut Vec<Problem>) {
    for path in extra_files(folder, listed) {
        problems.push(Problem::warning(
            Item::File(path.clone()),
            "not listed in venue.json; not read",
        ));
    }
}

/// Entries of a venue folder (and its `profiles/`) that `listed` does not name; `venue.json`
/// and the `profiles` folder itself are not counted.
pub(crate) fn extra_files(folder: &Path, listed: &BTreeSet<&str>) -> Vec<String> {
    let mut found = Vec::new();
    for (dir, prefix) in [
        (folder.to_path_buf(), ""),
        (folder.join("profiles"), "profiles/"),
    ] {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
            if prefix.is_empty() && (name == MASTER || (is_dir && name == "profiles")) {
                continue;
            }
            found.push(format!("{prefix}{name}"));
        }
    }
    found.retain(|p| !listed.contains(p.as_str()));
    found
}
