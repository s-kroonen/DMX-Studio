# Venue storage: layout of venues, fixture library, shows and packages

- **Issue**: DMX-12
- **Date**: 2026-12-04
- **Question**: Which storage layout holds venues, the fixture library, shows and export packages so that saves are safe, files move between Windows and Linux, hand edits are caught, and the operator can move or import a venue or only its fixtures?
- **Time-box**: 4h
- **Status**: answered
- **Sources**: [venue-config-2026-11-26.json](previous-version/venue-config-2026-11-26.json) (read 2026-12-04); [stack-api-storage-libraries.md](stack-api-storage-libraries.md) (read 2026-12-04); [ADR 0002](../decisions/0002-choose-the-stack.md) C-9 (read 2026-12-04)
- **Verified**: `cargo info`, 2026-12-04 (`scripts/verify-package` needs `jq`, not installed in the session): `serde` 1.0.229, `serde_json` 1.0.154, `thiserror` 2.0.21, `proptest` 1.12.0, `sha2` 0.11.3 (each MIT OR Apache-2.0)
- **Re-check by**: 2027-03-04

## Findings

- The v1 venue file (3 fixtures, 8 profiles) is 12,108 bytes and 553 lines as indented JSON. ([venue file](previous-version/venue-config-2026-11-26.json), measured 2026-12-04) (confidence: high)
- A generated large venue (200 fixtures, 50 profiles, 20 groups, 50 zones), built from the v1 records, is 181,164 bytes and 8,089 lines as indented JSON. Python's JSON parser loads it in 0.93 ms. (measured 2026-12-04) (confidence: high)
- Size and speed do not decide the layout; the uses do. The v1 file mixes the rig, the profiles, shows (animations, patterns) and sound settings in one file, so a fixture library, show files and partial import or export have no place in it. (v1 file, read 2026-12-04) (confidence: high)
- One fixture is 22 lines of indented JSON. With lists in a stable order and fields in a fixed order, a change to one fixture changes only its own lines. (measured 2026-12-04) (confidence: high)
- C-9 asks for a human-readable, versioned format with strict loading; `serde` rejects unknown fields; `serde_yaml` is deprecated, which leaves JSON and TOML. JSON matches the v1 file and the control surface (C-7). ([stack-api-storage-libraries.md](stack-api-storage-libraries.md), read 2026-12-04) (confidence: high)
- A folder of files has no single rename that replaces all files. Writing the complete new folder next to the old one and swapping the folders gives one point where the save takes effect; a leftover folder after a crash shows which state is complete. ASSUMPTION from rename semantics on NTFS and ext4; FR-015 tests it on both.
- Windows forbids `< > : " / \ | ? *` and names such as `CON` and `NUL` in file names and ignores case; Linux allows them and is case-sensitive. File names built from lower-case identifiers with only `a–z 0–9 - _` work on both. ASSUMPTION from the platform rules; FR-021 tests the name rules.
- A checksum per file in the master file tells a file edited outside the studio apart from one saved by it. SHA-256 (`sha2`) passes the project's insecure-hash rule; the checksum detects edits, it does not protect against tampering.

## Options and trade-offs

| Option | Library, shows, partial import | Atomic save | Hand edits found | Moves between PCs |
|---|---|---|---|---|
| A. One JSON file per venue | no place for them | one rename | whole file only | yes |
| B. Folder of JSON files with a master file | yes, one file per kind and per profile | folder swap | per file (checksum) | yes, with portable names |
| C. Folder without a master file | yes | folder swap | no | yes |
| D. Zip archive of option B | yes | one rename | per file | yes, one file |

## Recommendation

Option B for venues and the library: a folder per venue with a master file `venue.json` that
holds the format version and lists every file with its kind and SHA-256 checksum; one file each
for room, fixtures, groups and zones; one file per profile in `profiles/`; shows in `shows/`
(DMX-22). A venue keeps a copy of each profile it uses with the library profile it came from, so
a copied folder loads complete on another PC. Option D serves export packages (DMX-21): the same
layout in one zip file to move. Owner decision, 2026-12-04.

```text
<data>/                         Windows: %APPDATA%\DMX Studio   Linux: $XDG_DATA_HOME/dmx-studio
├── library/fixtures/<profile-id>.json              DMX-20
└── venues/<venue-id>/
    ├── venue.json              master file
    ├── room.json  fixtures.json  groups.json  zones.json
    ├── profiles/<profile-id>.json
    └── shows/<show-id>.json                         DMX-22
```

## Open points

- The real large-venue target for SC-005 (the working figure is 200 fixtures).
- The zip crate for packages, checked in DMX-21.
