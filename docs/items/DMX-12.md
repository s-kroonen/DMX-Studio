# DMX-12: Venue model: fixtures, patch, groups and room

## Goal

One typed model holds everything that describes a venue, and it saves to and loads from a venue
folder of JSON files without loss, on Windows and Linux. Every other part builds on it.

## Scope

- In: `crates/venue`: profiles, patch, groups, room, zones; the venue folder with a master file,
  checksums and a format version; safe save of the folder; load with error and warning levels;
  profile copies inside the venue; import of the old venue file.
- Out: fixture editor, UI, fixture library (DMX-20), packages and choosing what to import (DMX-21),
  show files (DMX-22).

## Research

- [Venue file of the previous version](../research/previous-version/venue-config-2026-11-26.json): the real fixtures and room.
- [Storage](../research/stack-api-storage-libraries.md): C-9.
- [Venue storage layout](../research/venue-storage-layout.md): a folder of JSON files with a master file; a large venue is about 180 KB and parses in under 1 ms.

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | A zone has a rule: dark, keep out, or both | the right reaction depends on the zone | owner |
| 2026-12-01 | The profile defines the beam; the default is a cone plus a margin | lights have different beam types | owner |
| 2026-12-01 | Default beam: 25 degree full cone, 5 degree margin on each side | start value, set per fixture | owner |
| 2026-12-01 | The laser profile imports and is disregarded until lasers are built | import works without loss | owner |
| 2026-12-02 | The acceptance criteria stand as written | reviewed | owner |
| 2026-12-02 | The cone is the only beam shape; other shapes come with fixtures that need them | no fixture in use needs another shape | owner |
| 2026-12-02 | The storage layout is chosen from research in the plan | a large venue in one text file is a lot of text | owner |
| 2026-12-04 | A venue is a folder of JSON files with a master file that lists them | library, shows, export and import need separate files; works on Windows and Linux | owner |
| 2026-12-04 | A venue keeps its own copy of each profile, with the library profile it came from | a venue moves to another PC complete | owner |
| 2026-12-04 | Load never refuses a venue for faulty items: faulty items load without output, problems are listed as errors or warnings | the operator keeps the work; safety stays on the output side | owner |
| 2026-12-04 | Fixture library, export and import, and show files are their own items | DMX-20, DMX-21, DMX-22 | owner |

## Spec

[`specs/001-DMX-12-venue-model/`](../../specs/001-DMX-12-venue-model/spec.md), written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- None.

## Next

- `/quality-review`, then the PR to `dev` (body: this record from "Issue" down).

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-02: criteria accepted by the owner; spec written on `feat/DMX-12-venue-model`.
- 2026-12-04: storage changed from one file to a folder of JSON files with a master file; load
  changed from refusing an invalid venue to loading faulty items without output (owner). Criteria
  for the patch, save and load and the old file changed to match. Fixture library, export and
  import, and show files split off as DMX-20, DMX-21 and DMX-22. Spec folder renamed to carry the key.
- 2026-12-05: `/speckit-analyze` found a missing safety rule: a missing or broken zones or room file
  left output on. Owner decisions: it switches every fixture off (`safety` tests); groups never
  change fixture output, a group with a missing fixture loads with the others. Criteria added for
  both; effect per file kind listed in the data model.
- 2026-12-05: `crates/venue` built per `tasks.md` (T001 to T041, T043); departures in the plan.
  Waits for the owner's review and manual checks.
- 2026-12-05: clippy on Linux failed on `sync_parent` in `save.rs` (code behind `cfg(unix)` is not
  checked on Windows); fixed with a let-chain, checked with `cargo clippy --target
  x86_64-unknown-linux-gnu`.
- 2026-12-05: manual checks on Fedora and Windows done (SC-001, SC-007); layout accepted by the
  owner (FR-016). SC-005 measured on the venue laptop on the SSD; the first measurement went to the
  tmpfs `/tmp`, so the timing setup sets `TMPDIR`.

## Issue

Closes: DMX-12

## What and why

## Acceptance criteria

- [ ] A profile describes channel map, fine channels, pan/tilt range and named ranges — verified by: unit tests with the fixtures in use
- [ ] A profile defines its beam: shape, angle (a range with zoom) and margin; without one it gets a 25 degree full cone and a 5 degree margin on each side — verified by: unit tests
- [ ] A profile defines how the light goes dark, and which channel ranges start built-in programs or movement — verified by: unit tests with the fixtures in use
- [ ] A zone has a shape and a rule (dark, keep out, both); a zone without a known rule loads as both — verified by: unit tests tagged `safety`
- [ ] A patch with overlapping addresses or past channel 512 is reported with the reason, and the fixtures involved have no output — verified by: unit test tagged `safety`
- [ ] Addresses carry a universe number (ASR-7) — verified by: unit test
- [ ] Save and load gives an equal venue; a newer format version is refused — verified by: round-trip test
- [ ] The master file lists every venue file with a checksum; a file edited outside the studio is reported, and every file is checked on every load — verified by: unit tests
- [ ] A position outside the room is a warning; a fixture with a missing profile has no output — verified by: unit tests tagged `safety`
- [ ] A missing or broken zones file or room file switches output off for every fixture; each other file kind has its own listed effect — verified by: unit tests per file kind, the zones and room ones tagged `safety`
- [ ] A group with a missing fixture loads with the fixtures that exist and a warning; groups never change a fixture's output — verified by: unit test
- [ ] A broken file gives an error, never a panic — verified by: fuzz target
- [ ] A failed or interrupted save keeps the previous venue loadable — verified by: test
- [ ] A venue folder saved on Windows loads equal on Linux and the other way — verified by: file name rules test; manual check on both systems
- [ ] A laser profile imports and saves without loss, and its fixtures have no output — verified by: unit test
- [ ] The old venue file imports; what does not import and what the import guessed are listed — verified by: test on the file

## How it was verified

- [x] `scripts/check all` passes locally on Windows (2026-12-05): 93 tests, 27 `safety` tests,
  coverage 93.9 % total and at or above 80 % of changed lines
- [x] Fuzz run of 600 s (`FUZZ_SECONDS=600 scripts/check fuzz`): no panic (SC-003)
- [x] Manual check: import of the old venue file and a venue folder moved between Fedora and Windows
  - Windows, 2026-12-05: SC-001 import gives 3 fixtures at 1/1, 1/15, 1/29 with output on, 8
    profiles, 6 skipped parts, 19 guessed values, 0 problems. SC-007: folder saved to
    `crates/venue/tests/data/saved-on-windows/papa-kamer`, compares equal on Windows. SC-005 on the
    Windows desktop (release): save 115 ms, load 10 ms.
  - Fedora, 2026-12-05 (owner, `ed4313c`): import, and load of the folder saved on Windows, done;
    folder saved to `crates/venue/tests/data/saved-on-linux/papa-kamer`.
  - Windows, 2026-12-05: the folder saved on Linux compares equal with 0 problems, and is byte for
    byte the same as the folder saved on Windows (SC-007 both ways; SC-001 gives the same venue on
    both systems).
- [x] Review of the venue folder layout against `docs/research/venue-storage-layout.md` (FR-016,
  T046): matches, accepted by the owner on 2026-12-05.
- [x] SC-005 on the venue laptop (Fedora, AMD Ryzen AI 7 350, btrfs on SSD, 2026-12-05):
  `TMPDIR=$PWD/target/disk-tmp cargo test -p venue --release --locked -- --ignored large_venue_timing --nocapture`
  gives save 55 to 76 ms, load 1.0 to 1.3 ms over three runs, each under 1 s. Without `TMPDIR` the
  test writes to `/tmp`, a tmpfs on Fedora, where `fsync` does not reach a disk: save 0.7 ms there,
  which does not count for SC-005.
- Not verified / known gaps: `scripts/check all` ran on Windows only; on Fedora the manual checks
  and the timing test ran. `sast` and `canary` were skipped (open rule sets not vendored).
  `scripts/verify-package` needs `jq`, which is missing; `cargo info` checked the crates instead.

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: `project.config` `FUZZ_CMD`, set by the owner
- Database or API contract change? yes: first version of the venue folder format
- Rollback: revert
