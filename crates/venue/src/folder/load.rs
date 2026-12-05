//! Loading a venue folder: recovery of a stopped save, the master file, every file checked.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;

use super::files::{ReadError, read_limited, sha256};
use super::master::{self, FileKind, MASTER};
use super::save::{remove_any, siblings};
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
        let bytes = match read_limited(&folder.join(&entry.path)) {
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
    let mut note = |reason: &str| problems.push(Problem::warning(Item::Venue, reason));
    if !folder.exists() && previous.exists() {
        fs::rename(&previous, folder).map_err(io(&previous))?;
        note("a save stopped half way; the earlier save is loaded");
    }
    if saving.exists() {
        remove_any(&saving).map_err(io(&saving))?;
        note("an unfinished save was removed; the last complete save is loaded");
    }
    if previous.exists() {
        remove_any(&previous).map_err(io(&previous))?;
        note("a save finished without removing the earlier copy; the copy was removed");
    }
    Ok(())
}

/// Files in the folder that venue.json does not list are not read (FR-020).
fn find_extra_files(folder: &Path, listed: &BTreeSet<&str>, problems: &mut Vec<Problem>) {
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
    for path in found.into_iter().filter(|p| !listed.contains(p.as_str())) {
        problems.push(Problem::warning(
            Item::File(path.clone()),
            "not listed in venue.json; not read",
        ));
    }
}
