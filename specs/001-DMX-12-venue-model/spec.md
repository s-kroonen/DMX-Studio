# Feature Specification: Venue model

**Feature Branch**: `feat/DMX-12-venue-model`

**Created**: 2026-12-02

**Status**: Approved (owner, 2026-12-04)
**Issue**: DMX-12 (record: `docs/items/DMX-12.md`)
**Work type**: feature
**AI level for this work**: ai-assist

**Input**: User description: "DMX-12 venue model, from docs/items/DMX-12.md (goal, scope, choices and acceptance criteria)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Describe the fixtures in use (Priority: P1)

The operator describes each kind of light once, as a profile: which channel does what, which
channels are fine channels, how far it pans and tilts, the named value ranges of a channel, the
beam it throws, how it goes dark, and which values start built-in programs or movement. Every
later part (aiming, the safety check, live control) reads these profiles instead of guessing.

**Why this priority**: Nothing else can drive a light without knowing its channels. The safety
check (DMX-14) needs to know how a light goes dark and which values make it move on its own.

**Independent Test**: Build the profiles of the fixtures in use (the two moving heads, the Beamz,
the light bar, the PARs, the smoke machine) and check each channel, range and beam value.

**Acceptance Scenarios**:

1. **Given** the 14-channel RGBW moving head, **When** its profile is built, **Then** pan and tilt
   have their fine channels, the pan range is 540 degrees and the tilt range 270 degrees.
2. **Given** a profile whose dimmer and strobe share one channel, **When** the profile is read,
   **Then** each function has its own value range on that channel.
3. **Given** a profile without a beam, **When** it is read, **Then** its beam is a full cone of
   25 degrees with a margin of 5 degrees on each side.
4. **Given** a profile with a zoom channel, **When** its beam is read, **Then** the beam angle is
   a range from the narrowest to the widest zoom.
5. **Given** a moving head whose macro channel starts built-in programs above a value, **When** the
   profile is read, **Then** that value range is marked as starting a built-in program or movement.
6. **Given** any profile, **When** it is read, **Then** it states the channel values that make the
   light dark.

---

### User Story 2 - Patch fixtures and catch a bad patch (Priority: P1)

The operator places fixtures on DMX addresses. Each address carries a universe and a channel. A
patch where two fixtures share a channel, or a fixture runs past channel 512, is reported with the
reason, and the fixtures involved send nothing until the patch is fixed, so one fixture's values
never reach another.

**Why this priority**: A wrong patch drives the wrong light. That is a safety problem as well as
a usability problem.

**Independent Test**: Patch the three fixtures of the old venue, then add an overlapping fixture and
one that ends past channel 512.

**Acceptance Scenarios**:

1. **Given** Moving Head 1 at universe 1, channel 1 (14 channels), **When** a second fixture is
   patched at channel 10 of universe 1, **Then** an error names both fixtures and the shared
   channels, and both fixtures have no output.
2. **Given** a 14-channel fixture, **When** it is patched at channel 500, **Then** an error says it
   ends at channel 513, and that fixture has no output.
3. **Given** the same fixture patched at channel 1 of universe 1 and channel 1 of universe 2,
   **When** the patch is checked, **Then** there is no error: the universes differ.

---

### User Story 3 - Describe the room, groups and zones (Priority: P1)

The operator describes the room (its name, size and floor shape), where each fixture hangs and how
it is turned, the groups fixtures belong to, and the zones in the room. Each zone has a shape and a
rule: light must stay dark there, beams must keep out, or both.

**Why this priority**: Aiming (DMX-13) and the safety check (DMX-14) work in room coordinates and
read the zones.

**Independent Test**: Build the room of the old venue with a zone of each rule and check every
value.

**Acceptance Scenarios**:

1. **Given** a zone with the rule "dark", **When** it is read, **Then** its rule is "dark".
2. **Given** a zone in a file whose rule is unknown or missing, **When** the venue loads, **Then**
   the zone's rule is "both" (dark and keep out) and a warning names the zone.
3. **Given** a group naming a fixture that does not exist, **When** the venue is checked, **Then**
   a warning names the group and the missing fixture, and the group loads with the fixtures that
   exist. Every fixture keeps its own control.
4. **Given** a fixture positioned outside the room, **When** the venue is checked, **Then** a
   warning names the fixture.

---

### User Story 4 - Save and load a venue folder without loss (Priority: P1)

The operator saves a venue and loads it later, on the same PC or on another one, on Windows or
Linux, and gets the same venue back. A venue is a folder of files with a master file that lists
them. Every file is checked on every load. A file changed outside the studio is reported. A
broken file gives a clear error and never crashes the app. A save that fails or is interrupted,
for example by a full disk, a pulled USB stick or a power cut, leaves the previous save loadable.

**Why this priority**: The venue is the operator's work. Losing it, or driving lights from a
half-read version of it, is the worst outcome.

**Independent Test**: Save a venue with every kind of data, load it, compare; edit a file by hand;
feed broken and newer files; interrupt a save at each step and load again.

**Acceptance Scenarios**:

1. **Given** a venue with profiles, fixtures, groups, a room and zones, **When** it is saved and
   loaded, **Then** the loaded venue equals the saved one.
2. **Given** a venue whose master file has a format version above the one the app knows, **When**
   it is loaded, **Then** it is refused with a message that names both versions.
3. **Given** a venue file edited outside the studio, **When** the venue loads, **Then** a warning
   names the file, and the content is checked like any other.
4. **Given** a truncated or garbled venue file, **When** the venue loads, **Then** an error names
   the file and the reason, the effect for that kind of file applies (data-model.md, "Effect of a
   missing or broken file"), and the app keeps running.
5. **Given** a venue whose zones file or room file is missing or broken, **When** it loads,
   **Then** an error names the file and every fixture has no output until it is fixed.
6. **Given** a saved venue, **When** a later save stops or fails at any step, **Then** loading
   gives a complete save, unchanged: the earlier one, or the later one once it has taken the
   folder's name.
7. **Given** a venue folder saved on Windows, **When** it is copied to Linux and loaded, **Then**
   it equals the original; the same from Linux to Windows.

---

### User Story 5 - Import the venue of the previous version (Priority: P2)

The operator imports the venue file of DMX Controller v1. Profiles, fixtures, patch, positions,
orientation, groups, room and zones come across. Everything that does not come across
(animations, patterns, sound settings, objects, animation points) is listed, and every value the
import had to guess is listed, so nothing is lost or invented without the operator knowing.

**Why this priority**: The real venue already exists in that file; typing it in again is slow and
error prone. It is P2 because the model and saving work without it.

**Independent Test**: Import `docs/research/previous-version/venue-config-2026-11-26.json` and
compare with the expected venue and the expected report.

**Acceptance Scenarios**:

1. **Given** the old venue file, **When** it is imported, **Then** the three fixtures sit at
   addresses 1, 15 and 29 of universe 1 with their positions and orientations, and the group
   "All lights" holds all three.
2. **Given** the old venue file, **When** it is imported, **Then** all 8 profiles are present,
   including the laser profile.
3. **Given** an old file with animations or sound functions, **When** it is imported, **Then** the
   report lists each part that did not import and each value that was guessed.

---

### User Story 6 - Keep laser profiles without driving them (Priority: P3)

A laser profile imports and saves without loss, but fixtures with that profile produce no output
until lasers are built and have their own safety rules.

**Why this priority**: Import works without loss; lasers stay off until their safety is designed.

**Independent Test**: Import, save and load the laser profile; check that a laser fixture reports
no output.

**Acceptance Scenarios**:

1. **Given** the laser profile, **When** it is saved and loaded, **Then** it is equal.
2. **Given** a fixture with the laser profile, **When** its output is asked for, **Then** it has
   none.

---

### Edge Cases

- A profile channel number above the profile's channel count, or two functions claiming one
  channel without separate value ranges: error on the profile; its fixtures have no output.
- A named range that overlaps another range of the same channel, or runs outside 0 to 255: error.
- A fixture whose profile is missing: error; the fixture has no output.
- Duplicate fixture, profile or zone identifiers: error on each duplicate (a zone used twice
  switches every fixture off, like any zone error). A group used twice: warning, since a group
  never changes output (FR-009, owner decision of 2026-12-05).
- Limits that keep a load within memory and time (owner decision of 2026-12-06): a floor or
  zone outline has at most 1024 points (more: error); `venue.json` lists at most 4096 files and
  no path twice (else the venue is refused); overlapping fixtures and overlapping ranges give one
  problem each, not one per pair.
- An earlier copy that holds a file a load cannot read (owner decisions of 2026-12-06), or a file
  changed outside the studio (owner decision of 2026-12-07, DMX-24): save and load never remove
  it; it stays as `<name>.backup-<seconds>` next to the folder, so content broken or edited
  by hand is never lost, whatever happened to the venue in between. Save and load never remove a
  backup.
- An old venue file with safety zones: the zones cannot be read, so the import gives an error and
  every fixture has no output until zones are drawn again (FR-024, owner decision of
  2026-12-06).
- A floor shape with fewer than 3 points or crossing edges: error on the room; aiming and zone
  checks that need the room stay off (no output for every fixture) until it is fixed.
- A zone shape with zero size (thinner than 1 mm along any axis, or an outline under 1 cm²):
  error on the zone; every fixture has no output until it is fixed,
  because a broken zone cannot protect anything.
- A beam angle of 0 or above 180 degrees, or a negative margin: error on the profile.
- A pan or tilt channel without a pan or tilt range: error on the profile; aiming needs the
  range. The v1 import lists the missing range (owner decision of 2026-12-06).
- A file listed in the master file that is missing, or a file in the folder that the master file
  does not list: error for the missing file, with the effect for its kind (FR-024); warning for the
  extra file, which is not read.
- A missing or broken zones file or room file: no zone can protect anything, so every fixture has
  no output (FR-024).
- A missing or broken groups file: no groups load; every fixture keeps its own control.
- A path in the master file that leaves the venue folder: the venue is refused.
- An empty file, a file of another kind, or a file far larger than any real venue: error, no crash,
  no unbounded memory use.
- A save to a place that cannot be written: error, the previous save stays.
- Universe 0 or channel 0: error (universes and channels count from 1).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A profile MUST describe its channel count, the function of each channel, fine
  channels for pan and tilt, the pan and tilt range in degrees, named value ranges per channel,
  and default values.
- **FR-002**: A profile MUST describe its beam with a shape, an angle (a single value or a range
  with zoom) and a margin. A profile without a beam MUST get a full cone of 25 degrees with a
  margin of 5 degrees on each side. The cone is the only shape in this feature.
- **FR-003**: A profile MUST state the channel values that make the light dark, and MUST mark the
  value ranges that start built-in programs, movement or a reset.
- **FR-004**: A profile MUST be able to describe separate parts of one fixture (such as the derby
  and spot cells of a light bar), each with its own channels.
- **FR-005**: A zone MUST have a shape and a rule: dark, keep out, or both. A zone whose rule is
  missing or unknown MUST load with the rule "both" and a warning.
- **FR-006**: An address MUST carry a universe number and a channel from 1 to 512.
- **FR-007**: A patch where two fixtures share a channel in the same universe, or a fixture ends
  past channel 512, MUST give an error that names the fixtures and channels, and the fixtures
  involved MUST have no output.
- **FR-008**: A fixture MUST hold its name, profile, address, position and orientation in the room,
  pan and tilt inversion, and pan and tilt offsets.
- **FR-009**: A group MUST hold a name and a list of fixtures. A group that names a missing fixture
  MUST load with the fixtures that exist and give a warning. A group problem MUST NOT change the
  output of any fixture: fixtures always keep their own control.
- **FR-010**: A room MUST hold a name, a size and a floor shape of 3 or more points.
- **FR-011**: Building or loading a venue MUST check every reference and value and list every
  problem found, each with a level: **error** (the item cannot be used safely: it has no output),
  or **warning** (the item works; the operator should look). A venue with problems still loads.
- **FR-012**: Saving and then loading a venue MUST give an equal venue. A zone with a missing or
  unknown rule comes back with its fallback `both` written (FR-005); the earlier copy stays as a
  backup (DMX-24).
- **FR-013**: A venue MUST be a folder with a master file that holds the format version and lists
  every venue file with its kind and checksum. A format version above the one the app knows MUST
  refuse the venue with both versions named.
- **FR-014**: Loading a broken, truncated or oversized file MUST give an error and MUST NOT crash
  the app or use unbounded memory.
- **FR-015**: A save that fails or stops at any step MUST leave the previous save intact and
  loadable; the next load MUST find and finish or undo a stopped save.
- **FR-016**: The files of a venue MUST be JSON, one file per kind of data (room, fixtures, groups,
  zones) and one file per profile, as decided by the owner on 2026-12-04
  ([research](../../docs/research/venue-storage-layout.md)).
- **FR-017**: A laser profile MUST import, save and load without loss; fixtures with a laser profile
  MUST have no output.
- **FR-018**: The venue file of DMX Controller v1 (format version 1) MUST import into a venue; every
  part that does not import and every value the import guessed MUST be listed by name.
- **FR-019**: A file whose checksum differs from the master file MUST give a warning that names the
  file; its content is checked like any other.
- **FR-020**: The master file MUST only name files inside the venue folder; a path that leaves the
  folder MUST refuse the venue. Files in the folder that the master file does not list MUST NOT be
  read.
- **FR-021**: File names MUST come from identifiers, never from names the operator types, and MUST
  be valid on both Windows and Linux (lower case, no characters or names Windows forbids).
- **FR-022**: A venue MUST hold its own copy of every profile it uses, with the library profile and
  revision it came from when there is one, so the folder loads complete on another PC.
- **FR-023**: A fixture positioned outside the room MUST give a warning that names the fixture.
- **FR-024**: A missing or broken file MUST have the effect listed for its kind in data-model.md
  ("Effect of a missing or broken file"); a missing, broken or rejected zones file or room file
  MUST switch output off for every fixture.

### Key Entities

- **Venue**: everything that describes one place: profiles, fixtures, groups, room, zones, and the
  problems found when it was built or loaded.
- **Master file**: format version, venue name and identifier, the list of venue files with kind
  and checksum.
- **Profile**: one kind of light in one channel mode: channels and their functions, fine channels,
  named ranges, defaults, pan and tilt range, beam, how it goes dark, ranges that start programs,
  movement or a reset, parts (cells), its kind (moving head, PAR, light bar, laser, smoke and so
  on), and the library profile it came from.
- **Beam**: shape (cone), angle or angle range, margin on each side.
- **Fixture**: one physical light: name, profile, address, position, orientation, inversion and
  offsets.
- **Address**: universe (from 1) and channel (1 to 512).
- **Patch**: the set of fixtures with their addresses; checked for overlap and range.
- **Group**: a name and a set of fixtures.
- **Room**: name, size, floor shape.
- **Zone**: a shape in the room and a rule (dark, keep out, both).
- **Problem**: level (error or warning), the item it concerns, the file and the reason.
- **Import report**: the parts of an old file that did not import and the values that were guessed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The real venue (the old venue file) imports in one step, with 0 fixtures, profiles or
  groups lost, and every skipped part and guessed value listed.
- **SC-002**: 100% of venues built in the tests come back equal after a save and a load.
- **SC-003**: 0 crashes over a fuzz run of at least 10 minutes of broken input to the loader.
- **SC-004**: An interrupted or failed save loses 0 data: the previous save loads unchanged in
  every failure case tested.
- **SC-005**: A large venue (200 fixtures, 50 profiles, 20 groups, 50 zones) saves and loads in
  under 1 second each on the venue laptop.
- **SC-006**: Every rule that switches output off (patch errors, broken profile references, broken
  or missing zones and room files, laser profiles, unknown zone rule loads as both) has a passing
  test tagged `safety`.
- **SC-007**: A venue folder moved between Windows and Linux loads equal in both directions.

## Assumptions

- The venue model has no user interface in this feature: the fixture editor and the UI are out of
  scope (DMX-16 and later). Choosing what to import, packages and moving with one file are DMX-21;
  the fixture library is DMX-20; show files are DMX-22.
- Animations, patterns, sound settings, room objects and animation points of the old file belong to
  later features; the import lists them and does not keep them.
- The cone is the only beam shape. Other shapes come with fixtures that need them; the beam keeps a
  shape field so they can be added.
- "No output" is a property of the model that the safety check (DMX-14) enforces on the output
  side; this feature sends nothing to hardware.
- The large-venue size in SC-005 is a working figure; the owner can raise it.
- Positions are in metres and angles in degrees, as in the old file.
- One venue is open at a time; two processes saving the same venue at once is out of scope.
- Old files from versions other than format version 1 are out of scope.

## Proof *(mandatory, dev-standard preset)*

| ID | How it is proven | Kind (test / manual / review) |
|----|------------------|-------------------------------|
| FR-001 | unit tests building the profiles of the fixtures in use, checking channels, fine channels, ranges, defaults, pan and tilt range | test |
| FR-002 | unit tests: profile without a beam gets 25 degree cone and 5 degree margin; zoom profile gets an angle range | test |
| FR-003 | unit tests on the moving heads and light bar: dark values and program, movement and reset ranges | test |
| FR-004 | unit test on the light bar profile: derby and spot cells with their channels | test |
| FR-005 | unit tests tagged `safety`: each rule round-trips; missing and unknown rule load as both with a warning | test |
| FR-006 | unit tests on the address: universe 0, channel 0 and 513 refused (`crates/venue/src/address.rs`) | test |
| FR-007 | unit tests tagged `safety`: overlap and past-512 give errors and no output; same channel in two universes is fine | test |
| FR-008 | round-trip test of a fixture with every field set | test |
| FR-009 | unit test: group with a missing fixture loads with the others and a warning; every fixture keeps its output | test |
| FR-010 | unit tests: floor shape with 2 points or crossing edges gives an error | test |
| FR-011 | unit test: venue with three faults lists all three with their levels and still loads | test |
| FR-012 | round-trip test over a venue with every kind of data, and generated venues; `safety_save_after_a_hand_edited_zone_rule_keeps_a_backup` for the zone rule fallback | test |
| FR-013 | unit tests: master file lists every file; higher format version refused, message names both versions | test |
| FR-014 | fuzz target on every file kind; unit tests on empty, truncated and oversized input | test |
| FR-015 | tests that stop a save after each step and load again | test |
| FR-016 | review of the folder layout against the research note; round-trip test reads the files | review |
| FR-017 | unit tests tagged `safety`: laser profile round-trips; laser fixture has no output | test |
| FR-018 | test importing `venue-config-2026-11-26.json`: expected venue and expected report | test |
| FR-019 | unit test: a file changed after saving gives a warning naming it | test |
| FR-020 | unit tests tagged `safety`: `..` and absolute paths refuse the venue; an unlisted file is not read | test |
| FR-021 | unit test on the file name rules: upper case, forbidden characters and reserved names | test |
| FR-022 | unit test: a saved venue folder loads with no library present | test |
| FR-023 | unit test: fixture outside the room gives a warning | test |
| FR-024 | unit tests per file kind, missing and broken; the zones and room cases are tagged `safety` | test |
| SC-001 | same test as FR-018; manual import of the old file on Fedora and Windows | manual |
| SC-002 | round-trip tests (FR-012) | test |
| SC-003 | fuzz run of at least 10 minutes, result in the handover | manual |
| SC-004 | interrupted-save tests (FR-015) | test |
| SC-005 | timing test on a generated large venue, run on the venue laptop | manual |
| SC-006 | `scripts/check safety` lists the tests named in FR-005, FR-007, FR-017, FR-020, FR-024 and they pass | test |
| SC-007 | manual: save on Windows, load on Fedora, and back | manual |

## Security & Data *(mandatory, dev-standard preset)*

- **User input** entering the system in this feature: venue folders (possibly edited by hand or
  copied from another PC) and old v1 files chosen by the operator. Each file is size-checked before
  reading, parsed into typed file types and checked in full (FR-011); errors switch output off for
  the items concerned.
- **Dangerous operations** reached by that input (network calls, file paths, shell, eval, queries,
  hardware commands): file reads and writes. Guards: a size limit on every read; paths from the
  master file must stay inside the venue folder (FR-020); file names come from checked identifiers
  (FR-021); the save writes a complete new folder before it replaces the old one (FR-015). No
  hardware output in this feature.
- **Secrets and personal data** touched: none. Venue names and room names are operator text and
  stay on the machine.
- **New dependencies**: `serde`, `serde_json`, `thiserror`, a checksum crate, and `proptest` for
  tests; named and justified in the plan.
