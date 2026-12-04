# Research: Venue model (DMX-12)

Full note: [docs/research/venue-storage-layout.md](../../docs/research/venue-storage-layout.md).

## R-1 Storage layout (FR-013, FR-016)

- **Decision**: a venue is a folder `<venue-id>/` with a master file `venue.json` (format version,
  venue id and name, list of files with kind and SHA-256 checksum), `room.json`, `fixtures.json`,
  `groups.json`, `zones.json` and `profiles/<profile-id>.json`. JSON indented with two spaces,
  fields in a fixed order, lists sorted by id, UTF-8, LF line endings. Owner, 2026-12-04.
- **Rationale**: the fixture library (DMX-20), show files (DMX-22) and partial import and export
  (DMX-21) need separate files; the master file names exactly what belongs to the venue; checksums
  show hand edits per file. A large venue is about 180 KB and parses in under 1 ms.
- **Alternatives considered**: one JSON file (no place for library, shows or partial import); a
  folder without master file (hand edits and stray files undetectable); TOML (weaker for nested
  lists, not the API format); binary (fails C-9).

## R-2 Safe save of a folder (FR-015)

- **Decision**: write the complete new folder to `<venue-id>.saving/` (every file flushed to disk,
  master file last), rename the current folder to `<venue-id>.previous/`, rename `.saving` to
  `<venue-id>/`, remove `.previous`. On load: a `.saving` folder without a complete master file is
  removed; when `<venue-id>/` is missing and `.previous` exists, `.previous` is renamed back. The
  load reports what it recovered as a warning.
- **Rationale**: at every step one complete copy exists and the name says which one; folder renames
  are single operations on NTFS and ext4.
- **Alternatives considered**: write files in place one by one (half-new venue after a crash); a
  master file as commit point over files with versioned names (more files, harder to read by hand).

## R-3 Checking on load: levels, never refused for content (FR-011, FR-013, FR-014, FR-019, FR-020)

- **Decision**: refused only when the venue cannot be read as a venue at all: master file missing
  or unreadable, a newer format version, or a path outside the folder. Everything else loads; each
  problem gets a level: **error** (item gets no output: broken file, broken reference, patch
  overlap, invalid value) or **warning** (works: checksum differs, position outside the room,
  unknown zone rule loaded as both, extra file, recovered save). Size limit 16 MiB per file, read
  before parsing. Unknown fields in a file are an error for that file.
- **Rationale**: the operator keeps the work (owner, 2026-12-04); safety holds because every error
  turns output off for the items concerned, and DMX-14 enforces "no output" on the output side.
- **Alternatives considered**: refuse an invalid venue (loses work, blocks a show over one typo).

## R-4 Output switched off by errors

- **Decision**: each error names the items it concerns. `Venue::has_output(fixture)` is false when
  the fixture, its profile, or its patch has an error, when its profile is a laser, when the room
  or any zone has an error, or when the room file or the zones file is missing, broken or rejected
  (no zone can protect anything, so everything stays dark). Groups never switch output off: a
  group with a missing fixture loads with the fixtures that exist and a warning, and a broken
  groups file loads no groups; fixtures keep their own control (owner, 2026-12-05). The effect per
  file kind is in data-model.md, "Effect of a missing or broken file".
- **Rationale**: one question for DMX-14 to ask per fixture; the rules sit in one place with `safety` tests.

## R-5 Fuzzing (FR-014, SC-003)

- **Decision**: `proptest` property tests that feed arbitrary bytes and mutated valid files of every
  kind to the loader and assert "problems or an equal venue, never a panic". A time-bounded run
  serves as `FUZZ_CMD`.
- **Rationale**: runs on the pinned stable toolchain on Windows and Linux.
- **Alternatives considered**: `cargo-fuzz` (needs nightly, weak Windows support).

## R-6 Geometry without a maths crate

- **Decision**: plain `f64` structs; floor-shape and point-in-room checks written by hand.
- **Rationale**: glam or nalgebra is chosen with the aim maths (DMX-13).

## R-7 Import of the v1 file (FR-018)

- **Decision**: a separate `import_v1` module with tolerant v1 types, mapped into a venue. The
  report lists skipped parts (`animations`, `patterns`, `audio`, `room.objects`,
  `room.animation_points`, unknown fields) and guessed values (dark values from the dimmer channel;
  program, movement and reset ranges from channel functions and labels). Choosing what to import
  is DMX-21.
- **Rationale**: keeps v1 tolerance out of the strict loader; guesses are visible.

## R-8 File names on Windows and Linux (FR-021)

- **Decision**: identifiers are 1 to 64 characters from `a–z 0–9 - _`, start with a letter or digit,
  and are not a Windows reserved name; file names are `<id>.json`. Identifiers in v1 that break the
  rule are lower-cased and cleaned on import, with a warning.
