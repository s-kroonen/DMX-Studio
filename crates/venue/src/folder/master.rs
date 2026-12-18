//! The master file `venue.json`: format version, venue identity and the list of files.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FORMAT_VERSION, Refused};
use crate::{Id, SafetySettings};

/// The name of the master file.
pub(crate) const MASTER: &str = "venue.json";

/// The most files `venue.json` may list; each listed file is read on every load.
pub const MAX_FILES: usize = 4096;

/// The master file of a venue folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Master {
    pub format_version: u32,
    pub id: Id,
    pub name: String,
    pub files: Vec<Entry>,
    /// Left out of the file for a new venue's settings, so older folders keep their bytes.
    #[serde(default, skip_serializing_if = "SafetySettings::is_default")]
    pub safety: SafetySettings,
}

/// One file of the venue folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    pub path: String,
    pub kind: FileKind,
    pub sha256: String,
}

/// What a file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FileKind {
    Room,
    Fixtures,
    Groups,
    Zones,
    Profile,
}

impl FileKind {
    /// The effect of a missing or broken file of this kind (data-model.md).
    pub fn effect(self) -> &'static str {
        match self {
            Self::Room => "no room: every fixture has no output",
            Self::Zones => "no zones: every fixture has no output",
            Self::Fixtures => "no fixtures load",
            Self::Groups => "no groups load; fixtures keep their own control",
            Self::Profile => "the profile is missing: its fixtures have no output",
        }
    }
}

/// Reads the master file: version first, then the strict form, then the paths (FR-013, FR-020).
pub(crate) fn parse(bytes: &[u8]) -> Result<Master, Refused> {
    let reason = |e: serde_json::Error| Refused::MasterFile {
        reason: e.to_string(),
    };
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(reason)?;
    let found = value
        .get("format_version")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| Refused::MasterFile {
            reason: "no format_version".into(),
        })?;
    if found > u64::from(FORMAT_VERSION) {
        return Err(Refused::NewerVersion {
            found,
            known: FORMAT_VERSION,
        });
    }
    if found == 0 {
        return Err(Refused::MasterFile {
            reason: "format_version 0 does not exist".into(),
        });
    }
    let master: Master = serde_json::from_value(value).map_err(reason)?;
    if master.files.len() > MAX_FILES {
        return Err(Refused::MasterFile {
            reason: format!(
                "lists {} files; at most {MAX_FILES} allowed",
                master.files.len()
            ),
        });
    }
    let mut singles = BTreeMap::new();
    let mut paths = std::collections::BTreeSet::new();
    for entry in &master.files {
        if !is_safe_path(&entry.path) {
            return Err(Refused::PathOutsideFolder {
                path: entry.path.clone(),
            });
        }
        if !paths.insert(entry.path.as_str()) {
            return Err(Refused::MasterFile {
                reason: format!("lists {} twice", entry.path),
            });
        }
        if entry.kind != FileKind::Profile && singles.insert(entry.kind, ()).is_some() {
            return Err(Refused::MasterFile {
                reason: format!("more than one {:?} file", entry.kind).to_lowercase(),
            });
        }
    }
    Ok(master)
}

/// True for a relative path inside the folder ending in `.json`: segments of `a–z 0–9 - _ .`
/// joined by `/`. No segment is empty, ends in `.` (Windows drops a final dot, so
/// `profiles./x.json` would name `profiles/x.json`) or is a Windows device name.
pub(crate) fn is_safe_path(path: &str) -> bool {
    let segment_ok = |s: &str| {
        !s.is_empty()
            && s != "."
            && s != ".."
            && !s.ends_with('.')
            && !crate::id::is_reserved(s)
            && s.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.')
            })
    };
    path.ends_with(".json") && path != MASTER && path.split('/').all(segment_ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety_paths_outside_the_folder_are_refused() {
        for path in [
            "../x.json",
            "profiles/../../x.json",
            "/etc/x.json",
            "C:/x.json",
            "c:x.json",
            "profiles\\x.json",
            "./x.json",
            "profiles//x.json",
            "profiles./x.json",
            "profiles../x.json",
            "x.txt",
            "venue.json",
            "",
        ] {
            assert!(!is_safe_path(path), "{path}");
        }
        assert!(is_safe_path("profiles/generic-par-rgb-4ch.json"));
        assert!(is_safe_path("room.json"));
    }

    #[test]
    fn safety_windows_device_names_are_refused() {
        for path in [
            "con.json",
            "aux.json",
            "nul.json",
            "profiles/com3.json",
            "com0.json",
            "profiles/lpt0.json",
            "lpt1/x.json",
            "prn.x.json",
        ] {
            assert!(!is_safe_path(path), "{path}");
        }
        assert!(is_safe_path("profiles/console-4ch.json"));
        assert!(is_safe_path("com10.json"));
    }

    #[test]
    fn version_is_read_before_the_rest() {
        let newer = br#"{"format_version": 2, "anything": "else"}"#;
        assert_eq!(
            parse(newer),
            Err(Refused::NewerVersion { found: 2, known: 1 })
        );
        assert!(matches!(
            parse(br#"{"format_version": 0}"#),
            Err(Refused::MasterFile { .. })
        ));
        assert!(matches!(parse(b"[]"), Err(Refused::MasterFile { .. })));
        assert!(matches!(
            parse(b"not json"),
            Err(Refused::MasterFile { .. })
        ));
    }

    #[test]
    fn two_room_files_are_refused() {
        let json = br#"{"format_version":1,"id":"v","name":"v","files":[
            {"path":"room.json","kind":"room","sha256":""},
            {"path":"room2.json","kind":"room","sha256":""}]}"#;
        assert!(matches!(parse(json), Err(Refused::MasterFile { .. })));
    }

    fn master_with(paths: impl Iterator<Item = String>) -> Vec<u8> {
        let files: Vec<String> = paths
            .map(|p| format!(r#"{{"path":"{p}","kind":"profile","sha256":""}}"#))
            .collect();
        format!(
            r#"{{"format_version":1,"id":"v","name":"v","files":[{}]}}"#,
            files.join(",")
        )
        .into_bytes()
    }

    #[test]
    fn a_path_listed_twice_is_refused() {
        let json = master_with(
            ["profiles/a.json", "profiles/a.json"]
                .map(String::from)
                .into_iter(),
        );
        let result = parse(&json);
        assert!(
            matches!(&result, Err(Refused::MasterFile { reason }) if reason.contains("twice")),
            "{result:?}"
        );
    }

    #[test]
    fn more_files_than_the_limit_are_refused() {
        let at_limit = master_with((0..MAX_FILES).map(|i| format!("profiles/p{i}.json")));
        assert!(parse(&at_limit).is_ok());
        let over = master_with((0..=MAX_FILES).map(|i| format!("profiles/p{i}.json")));
        let result = parse(&over);
        assert!(
            matches!(&result, Err(Refused::MasterFile { reason }) if reason.contains("4096")),
            "{result:?}"
        );
    }
}
