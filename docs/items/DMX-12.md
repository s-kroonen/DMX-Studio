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
| 2026-12-05 | Save refuses a target that is not a venue folder or empty; load leaves such leftovers alone | save and load delete only venue copies | owner |
| 2026-12-05 | Guessed dark values stay in the import report, without a warning on the venue | the import UI shows the report | owner |
| 2026-12-06 | A v1 file with safety zones imports with an error and every fixture off | the zone format is unknown; no zones means no output | owner |
| 2026-12-06 | Limits on outlines (1024 points) and master-file entries (4096, no path twice); one problem per overlapping fixture or range | a small file must not exhaust memory or time | owner |
| 2026-12-06 | A venue that loaded with an unreadable file saves, and the earlier save stays as a backup | a typo in one file never loses its content on the next save | owner |
| 2026-12-06 | Backups are decided from the copy on disk: an earlier copy with a file that does not read is never removed | the venue in memory forgets its load errors once edited | owner |
| 2026-12-06 | A v1 channel with two functions and no value ranges is a profile error, its fixtures without output | the spec edge case; DMX-14 cannot know which function a value means | owner |
| 2026-12-06 | A pan or tilt channel needs its range; a zone is at least 1 mm along each axis | aiming needs the range; a thinner zone protects nothing | owner |
| 2026-12-06 | Third review: fix the real bugs and cheap hardening; total size and count limits, problem caps and the unknown zone rule on save go to a follow-up item | keeps this change to the venue model | owner |

## Spec

[`specs/001-DMX-12-venue-model/`](../../specs/001-DMX-12-venue-model/spec.md), written with `/speckit-specify` before the code. The criteria below are its input.

## Open questions

- None.

## Next

- Owner: in RustRover, reload `.run/` and run "scripts/check docs" (folder "Checks") and
  "cargo build" (folder "Build") once, to confirm both start on Windows. Then commit
  the run configurations and the exceptions fix, and push; CI on PR #7 is green apart from the
  owner's review. A person reviews the change; the review above is by quality-reviewer only.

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
  checked on Windows); fixed (clippy `collapsible_if`), checked with `cargo clippy --target
  x86_64-unknown-linux-gnu`.
- 2026-12-05: manual checks on Fedora and Windows done (SC-001, SC-007); layout accepted by the
  owner (FR-016). SC-005 measured on the venue laptop on the SSD; the first measurement went to the
  tmpfs `/tmp`, so the timing setup sets `TMPDIR`.
- 2026-12-05: `/quality-review` (verdict: needs changes). Fixed: a panic in the patch check on a
  profile with 0 channels, save and load deleting folders that are not venue copies (owner
  decision: refuse), Windows device names and non-regular files in the folder, duplicate zone
  identifiers as errors, weak tests; fuzz tests strengthened. Guessed dark values stay in the
  import report (owner decision).
- 2026-12-06: second and third `/quality-review` (needs changes). Fixed: overlap checks sort and
  sweep, outline and master-file limits, v1 safety zones switch all off, unlisted files and links
  on the way to a file stop save and load, outlines must enclose an area, save reads every file
  back and refuses values that do not save, colliding v1 identifiers get a suffix. Follow-up items
  in `TODO.md` for limits on files from outside and for `verify-package`.
- 2026-12-06: fourth `/quality-review` (needs changes). Fixed: a stopped first save into an empty
  folder blocked later saves, colliding v1 identifiers took quadratic time, save wrote files above
  the read limit, a v1 room without a size switched output off without a problem, `com0` and
  `lpt0`, the fuzz seed is printed and replayable. Contradictory profile values (two dark values
  per channel, pan and tilt on one channel) go to a person as a follow-up item (constitution VII).
- 2026-12-06: fifth `/quality-review` (needs changes). Fixed: a save after loading an unreadable
  file keeps the earlier save as a backup (owner decision), save refuses more than 4096 files,
  write and swap errors have tests, a removal that stops part-way never blocks the next save, a
  leftover that cannot be removed does not stop the load, the v1 import lists the parts it drops
  (the real file: 7 skipped parts, one more than the manual SC-001 check of 2026-12-05 shows).
  An unknown v1 `fixture_type` (safety) and the zoom angle rule are follow-up items.
- 2026-12-06: sixth `/quality-review` (needs a person's decision). Owner decisions: backups from
  the copy on disk, a shared v1 channel is a profile error. Fixed with tests: an edited venue, a
  retried save and a load after a stop all keep the unread file; the shared channel switches its
  fixtures off after a save and a load; a pan or tilt channel needs its range; zones are at least
  1 mm; report paths use the list index; the fuzz cases load, save and load. The real v1 import
  gives one error, on the unused shared-channel profile; the three fixtures keep output.
  Backups that pile up and group content rewritten on save are follow-up items.
- 2026-12-07: CI on PR #7. SAST (opengrep) flags `temp-dir` in tests and `args` in the example
  tool. Owner decision: tests use `tempfile` (dev only, random private folders); the `args`
  finding goes to the exceptions register as a draft for the owner. `scripts/verify-package`
  checked all six crates. Title, size, guardrail and test-change labels are for the owner.

## Issue

Closes: DMX-12

## What and why

The first crate of the studio: `crates/venue` holds the venue model (profiles, fixtures, patch,
groups, room, zones) and its checks, saves it as a venue folder of JSON files with a master file
and checksums, loads it back with every problem listed, and imports the venue file of the previous
version. Every later part (aim maths, safety check, engine, UI) reads its venue from here.

Faulty parts load without output instead of refusing the whole venue: a bad patch, profile, room
or zone file switches the fixtures involved, or all of them, off, and a `safety` test covers each
rule. A save writes a complete copy before it swaps folders, never deletes anything that is not a
venue copy, and a stopped save leaves the earlier or the new venue to load.

Review notes: `quality-reviewer` findings and how each was handled are under "PRs labelled
`agent`"; departures from the plan are in `specs/001-DMX-12-venue-model/plan.md`.

## Acceptance criteria

- [x] A profile describes channel map, fine channels, pan/tilt range and named ranges — verified by: unit tests with the fixtures in use
- [x] A profile defines its beam: shape, angle (a range with zoom) and margin; without one it gets a 25 degree full cone and a 5 degree margin on each side — verified by: unit tests
- [x] A profile defines how the light goes dark, and which channel ranges start built-in programs or movement — verified by: unit tests with the fixtures in use
- [x] A zone has a shape and a rule (dark, keep out, both); a zone without a known rule loads as both — verified by: unit tests tagged `safety`
- [x] A patch with overlapping addresses or past channel 512 is reported with the reason, and the fixtures involved have no output — verified by: unit test tagged `safety`
- [x] Addresses carry a universe number (ASR-7) — verified by: unit test
- [x] Save and load gives an equal venue; a newer format version is refused — verified by: round-trip test
- [x] The master file lists every venue file with a checksum; a file edited outside the studio is reported, and every file is checked on every load — verified by: unit tests
- [x] A position outside the room is a warning; a fixture with a missing profile has no output — verified by: unit tests tagged `safety`
- [x] A missing or broken zones file or room file switches output off for every fixture; each other file kind has its own listed effect — verified by: unit tests per file kind, the zones and room ones tagged `safety`
- [x] A group with a missing fixture loads with the fixtures that exist and a warning; groups never change a fixture's output — verified by: unit test
- [x] A broken file gives an error, never a panic — verified by: fuzz target
- [x] A failed or interrupted save keeps the previous venue loadable — verified by: test
- [x] A venue folder saved on Windows loads equal on Linux and the other way — verified by: file name rules test; manual check on both systems
- [x] A laser profile imports and saves without loss, and its fixtures have no output — verified by: unit test
- [x] The old venue file imports; what does not import and what the import guessed are listed — verified by: test on the file

## How it was verified

- [x] `scripts/check all` on Windows (2026-12-06, at commit 8a811ba with the Linux folder saved on
  Fedora): every stage passes; 145 tests, 53 `safety` tests, coverage 95.3 % total and at or above
  80 % of changed lines. `sast` and `canary` are skipped (open rule sets not vendored).
  `cargo clippy --target x86_64-unknown-linux-gnu` is clean.
- [x] Fuzz run of 600 s on the code of the fifth round (2026-12-06, seed 1796567159): 12 536
  cases, no panic (SC-003). On the current code (2026-12-06, seed 1796595062): 7 268 cases in
  600 s, each one loaded, saved and loaded again, no panic and no change to the venue.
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
  - Windows, 2026-12-06, after the review fixes: SC-001 import gives the same 3 fixtures with
    output on, 8 profiles, 7 skipped parts (one more: a strobe range on a profile without a strobe
    channel), 19 guessed values, and 1 error on the unused profile
    `cheap-par-shared-dimmer-strobe-4ch` (dimmer and strobe on one channel). The Windows folder is
    saved again; the Linux folder waits for the owner.
- [x] Review of the venue folder layout against `docs/research/venue-storage-layout.md` (FR-016,
  T046): matches, accepted by the owner on 2026-12-05.
- [x] SC-005 on the venue laptop (Fedora, AMD Ryzen AI 7 350, btrfs on SSD, 2026-12-05):
  `TMPDIR=$PWD/target/disk-tmp cargo test -p venue --release --locked -- --ignored large_venue_timing --nocapture`
  gives save 55 to 76 ms, load 1.0 to 1.3 ms over three runs, each under 1 s. Without `TMPDIR` the
  test writes to `/tmp`, a tmpfs on Fedora, where `fsync` does not reach a disk: save 0.7 ms there,
  which does not count for SC-005.
- Not verified / known gaps: `scripts/check all` ran on Windows only; on Fedora the manual checks
  and the timing test ran. `sast` and `canary` were skipped (open rule sets not vendored).
  `scripts/verify-package` checked the six crates on 2026-12-07 (plan, *New dependencies*).
  The locked-leftover test runs on Windows only. Not watched failing before their fix: the tests
  for the file-count limit on save, the size limit on save, the non-finite value, and the
  shared-channel import (each covers code the branch did not have before).

## PRs labelled `agent`

Reviewed by quality-reviewer, not yet by a person. The branch has six review rounds; the
findings of each are fixed or decided by the owner (Choices table and log above, plan
"Departures during build"). The last review, unchanged (a code block, so the writing check reads
it as quoted text):

```text
## Quality review: DMX-12 venue model (working tree vs `origin/dev`)

The main risk in this round is the new backup on save. It only works when the venue is saved exactly as it was loaded. Changing a venue in any way turns it off, and two failure paths can also delete the unread file. One import rule contradicts the approved spec's safety edge case.

### Findings (worst first)

**1. High: the backup is lost as soon as the venue is rebuilt.** Rules: spec.md:187-189 ("the unread content is never lost"), contracts/venue-crate.md:26-27, constitution III.
- Save decides on a backup only from `venue.problems()` (`crates/venue/src/folder/save.rs:100`, `:121-126`).
- `Venue::build` (`crates/venue/src/venue.rs:46-48`) starts with no problems, and `build_with` is `pub(crate)`. `Venue` has no way to change its parts.
- So the only way to change a venue is `Venue::build(parts)`, and that drops every error on `Item::File`.
- Result: load a venue with a broken file, change anything, save. No backup is made, and `save.rs:107` removes the earlier save that still holds the unread file.
- This stays hidden until an editor exists (DMX-16). It defeats the owner's stated reason: "a typo in one file never loses its content on the next save".
- The only test, `tests/save_interrupted.rs:268-293`, saves the loaded venue unchanged.
- A person decides the mechanism: carry the flag through a rebuild, or check what is on disk at save time.

**2. Medium: two failure paths delete the unread content.** Rule: spec.md:187-189. Neither path has a test.
- (a) If the backup rename fails (`save.rs:103`, step "clean up"), save returns an error and the old copy stays as `.previous`. A retried save then removes it at `save.rs:79-80` before the swap. That copy is the only one holding the unread file.
- (b) A stop at `Stop::BeforeCleanup` while a venue has an unreadable file leaves the same `.previous`. The next `load` removes it (`folder/load.rs:136-162`).
- Removing `.previous` on load is owner-deferred (2026-12-05). The backup decision (2026-12-06) came later and contradicts it here, so a person needs to settle which wins.

**3. Medium (safety, constitution VII): the import hides a shared channel instead of switching the fixture off.** Rule: spec.md:176-177, which says two functions on one channel without separate value ranges are an error on the profile, and its fixtures have no output.
- `crates/venue/src/import_v1.rs:398-404` keeps only the first function, adds one note to the report, and the profile has no error.
- The first function is the alphabetically first one, because `serde_json` is used without `preserve_order`.
- Example: v1 `{"dimmer":4,"strobe":4}` with no `role_ranges` imports as a plain 0-255 dimmer with output on. The strobe values are gone, so DMX-14 cannot know them.
- No test covers this. The owner-deferred list does not cover it.

**4. Medium-low: the import drops pan and tilt ranges without listing them.** Rules: FR-018, FR-001.
- `import_v1.rs:302-318`: when `pan_range_deg` or `tilt_range_deg` is missing or not a number, `v.get(range)?` gives `None`. The axis is dropped with no note in the report.
- `Profile::check` (`crates/venue/src/profile.rs:315-330`) does not require an axis when a `Pan` or `Tilt` channel exists.
- Result: a moving head imports with output on and no pan or tilt range.

**5. Low: one import report path points at an entry that does not exist.** Rule: FR-018 (listed by name).
- `import_v1.rs:442` builds `custom_channels[{number}]` from the channel number, not the list index.
- The test locks this in: `import_v1.rs:742` expects `custom_channels[2]` for a list with one entry, which is index 0.

**6. Low: a box zone has no minimum size.**
- `crates/venue/src/zone.rs:125-130` accepts `min < max` by any amount, for example 1e-300. Outlines must enclose at least 1 cm² (`crates/venue/src/room.rs:81`, `:115`).
- A box zone that protects nothing therefore passes with output on. This matches the spec's "zero size" wording only literally.

**7. Low: backups pile up, and a complete first save can be deleted.**
- Every save of a venue that still carries an `Item::File` error adds another `<name>.backup-<seconds>` (`save.rs:100-105`), with no limit.
- `load` deletes a complete `.saving` (with `venue.json`) when no earlier save exists (`load.rs:136-160`). `tests/save_interrupted.rs:62-67` checks this behaviour.

**8. Low: group content changes on save with no backup.**
- `crates/venue/src/group.rs:34-60` and `venue.rs:72-78` drop group members that point to missing fixtures and replace a colour that is not `#rrggbb`. Each is only a warning, and save then writes the changed group.
- FR-009 allows it, but hand-edited content on disk is lost.

**9. Low: the fuzz test never saves a damaged venue.**
- `crates/venue/tests/fuzz_load.rs:130-147` runs load, import and build on damaged input, but never load → save → load.
- That chain is where the backup logic and "save writes something the next load reads differently" would show up.

### Checklist

1. **Spec: finding.** `scripts/check proof`: PASS, so every FR- and SC- has a row in the Proof table. I spot-checked `tests/hand_edits.rs:198-214` (zones and room files): `all_off` fails if the rule breaks. Two gaps: spec.md:176-177 is not proven for the import (finding 3), and spec.md:187-189 is proven only for a save with no change (findings 1 and 2).
2. **Tests not weakened: ok against `dev`.** Every test file is new in the patch, with no removed or skipped asserts. I could not check changes to tests between `HEAD` and the uncommitted working tree; the patch is against `dev` only.
3. **Scope: ok.** The 24 files under `tests/data/` are explained in plan.md:193-195, and `.run/` with the example in plan.md:199-201. The DMX-20/21/22 records follow the owner's choice of 2026-12-04.
4. **Constitution:**
   - VII: finding (3, 4).
   - III: finding (1, 2 have no proof).
   - IV: ok. Every read is size-limited, only regular files are read, no link is followed, paths stay inside the folder, Windows device names are refused.
   - VI: ok.
   - V: ok. No watermarks in the diff.
   - II: ok.
5. **New dependencies: partly not verifiable.**
   - Direct crates are named with a reason in plan.md:28-34; all are MIT OR Apache-2.0.
   - `scripts/verify-package` did not run (`jq` missing); `TODO.md:769` covers it.
   - New transitive crates are unverified: `borsh` (through `bit-vec`), `core_detect` (through `proptest`), `zmij` (through `serde_json`), `hybrid-array`.
6. **Security & Data: ok.** Every entry point validates its input. No secrets and no user paths in the diff. Errors carry file paths and system messages only, in a local app.
7. **Guardrails: ok.** Only `project.config` `FUZZ_CMD` changed. It is the owner's change and is listed in plan.md:59-61 and in the item record's Risk section.
8. **Handover: ok.** Each item under "Not verified" has a `TODO.md` follow-up. The 600 s fuzz result is still pending.

**Not verifiable:** the 600 s fuzz run (SC-003); `scripts/check all` on Linux; the locked-leftover test, which runs on Windows only (`tests/save_interrupted.rs:367`).

Verdict: needs a person's decision

The mechanism behind findings 1 and 2 is a data-handling design choice. Finding 3 is a safety rule, which constitution VII leaves to a person.

If there are only five minutes: read `crates/venue/src/folder/save.rs:100` together with `crates/venue/src/venue.rs:46-48`. Any rebuild of a loaded venue drops the errors that trigger the backup, so the next save deletes the unread file.
```

How each finding of the last review was handled:

| Finding | Handling |
|---|---|
| 1. Backup lost when the venue is rebuilt | Fixed (owner decision): the backup is decided from the copy on disk; test `safety_an_edited_venue_still_keeps_the_unread_file_as_a_backup` |
| 2. Two failure paths delete the unread content | Fixed by the same rule in save (prepare, clean-up) and load; tests `safety_a_retried_save_keeps_the_unread_file_as_a_backup`, `safety_load_keeps_an_unread_earlier_copy_as_a_backup` |
| 3. Shared v1 channel hidden, output on | Fixed (owner decision, spec edge case): both functions as overlapping ranges, a profile error, output off after a save and a load; test `safety_a_v1_channel_with_two_functions_switches_its_fixtures_off` |
| 4. Pan and tilt ranges dropped without a note | Fixed: a report note, and a pan or tilt channel without its range is a profile error; test `safety_a_pan_or_tilt_channel_without_a_range_is_an_error` |
| 5. Report path uses the channel number | Fixed: the list index; test `dropped_v1_values_are_listed` |
| 6. Box zone without a minimum size | Fixed: 1 mm along every axis, box and prism; test `safety_a_zone_thinner_than_a_millimetre_is_an_error` |
| 7. Backups pile up; a complete first save in `.saving` removed by load | Follow-up item in `TODO.md` (owner decision), covering both: backups kept and listed, and a complete `.saving` without an earlier save |
| 8. Group content changed on save | Follow-up item in `TODO.md` |
| 9. Fuzz never saves a damaged venue | Fixed: every fuzz case loads, saves and loads again and compares the parts |
| New transitive crates (`borsh`, `core_detect`, `zmij`, `hybrid-array`) | Not verified; part of the `verify-package` follow-up item |

## Risk

- Touches guardrail files (.guardrails)? yes: `project.config` `FUZZ_CMD`, set by the owner
- Database or API contract change? yes: first version of the venue folder format
- Rollback: revert
