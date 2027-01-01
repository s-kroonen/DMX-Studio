# Feature Specification: Limits for venue files from outside

**Feature Branch**: `claude/admiring-archimedes-ex6cop`

**Created**: 2027-01-01

**Status**: Draft (waits for the owner)
**Issue**: DMX-29 (record: `docs/items/DMX-29.md`)
**Work type**: feature
**AI level for this work**: agentic

**Input**: User description: "DMX-29 limits for venue files that come from outside (total size, item counts, problem counts), from docs/items/DMX-29.md."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Refuse a venue folder that is too large (Priority: P1)

The operator opens a venue folder from another PC or person. When the folder is larger or holds
more items than any real rig needs, the studio refuses it at once and says which limit it passes
and by how much. The studio stays responsive and never loads a part of such a venue.

**Why this priority**: The folder load is the main way content from outside enters the studio.

**Independent Test**: Generate folders at and just above each limit and load them.

**Acceptance Scenarios**:

1. **Given** a folder whose files together pass the total size limit, **When** it is loaded,
   **Then** it is refused with the limit in the reason, before the listed files are read.
2. **Given** a folder with one fixture, group, profile or zone more than its limit, **When** it is
   loaded, **Then** it is refused, and the reason names the kind, the count and the limit.
3. **Given** a folder at exactly the limit of each kind, **When** it is loaded, **Then** it loads.
4. **Given** the real venue, **When** it is loaded, **Then** the venue, its problems and its
   outputs are the same as without the limits.

---

### User Story 2 - Refuse a v1 file with too many items (Priority: P1)

The operator imports a venue file of the previous version. The same count limits apply, so an
import never makes a venue that a folder load refuses.

**Why this priority**: The v1 file has no count limit at all.

**Independent Test**: Generate v1 files at and just above each limit and import them.

**Acceptance Scenarios**:

1. **Given** a v1 file with one item more than the limit of a kind, **When** it is imported,
   **Then** it is refused, and the reason names the kind, the count and the limit. Items the import
   would skip count as well.
2. **Given** the real v1 file, **When** it is imported, **Then** the venue and the report are the
   same as without the limits.

---

### User Story 3 - Read the problem list (Priority: P2)

The operator opens a venue with a fault that repeats many times, such as a group that lists one
fixture thousands of times. The problem list shows the first ones and says how many more there are.

**Why this priority**: The venue loads without it, but the list is unreadable and takes memory.

**Independent Test**: Build venues with many problems on one item and count the list.

**Acceptance Scenarios**:

1. **Given** a group with 2000 repeated members, **When** the venue loads, **Then** the list holds
   20 warnings for that group and one line that says how many more were left out.
2. **Given** an item with many warnings and one error, **When** the venue loads, **Then** the error
   is in the list.
3. **Given** an item whose errors are cut, **When** its output is asked for, **Then** the answer is
   the same as with the full list.

---

### User Story 4 - Never save a venue the studio cannot open (Priority: P2)

The operator edits a venue past a limit and saves. The save refuses with the same reason, and the
earlier save stays.

**Why this priority**: Without it, the limit turns a large save into lost work.

**Independent Test**: Save venues just above each limit over an earlier save, then load.

**Acceptance Scenarios**:

1. **Given** a venue above a limit, **When** it is saved, **Then** the save fails with the kind, the
   count and the limit, and the earlier save loads unchanged.

### Edge Cases

- One file above the limit per file (16 MiB): an error on that file, as in DMX-12. It is never
  read, so it does not count toward the total.
- A file that grows between the size check and the read: the read stops at what is left of the
  total, and the venue is refused.
- A listed file that is missing, a link or not a regular file: the same error as in DMX-12.
- More profile files than the profile limit: refused before any of them is read, also when some
  are missing.
- Thousands of files in the folder that `venue.json` does not list: 20 warnings and one line with
  the number left out.
- A very long name or text inside a repeated problem: the problem quotes the first 40 characters.
- An earlier copy next to the folder that is over a limit: kept as a backup, never removed.
- A zone outline above 1024 points: an error on the zone with every fixture off, as in DMX-12.
- A problem list with exactly 20 entries for an item: no extra line.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Loading MUST refuse a venue folder whose files to read, `venue.json` included,
  together pass the total size limit. The check MUST use file sizes before any listed file is read,
  and the reading itself MUST stop at the limit.
- **FR-002**: Loading MUST refuse a venue that holds more items of a kind than its limit. The kinds
  and values are in [data-model.md](data-model.md), "Limits".
- **FR-003**: The v1 import MUST apply the same count limits, counting the entries in the file.
- **FR-004**: A refusal MUST name the kind, the count found and the limit. A venue over a limit
  MUST NOT load in part.
- **FR-005**: Saving MUST refuse a venue above the total size limit or a count limit, and MUST leave
  the earlier save unchanged.
- **FR-006**: The problem list MUST hold at most 20 errors and 20 warnings per item. When more were
  found, one line per item and level MUST state how many were left out, at that level.
- **FR-007**: Leaving problems out of the list MUST NOT change which fixtures have output.
- **FR-008**: The import report MUST hold at most 100 skipped and 100 guessed notes per item of the
  v1 file, with a line that states how many were left out.
- **FR-009**: A problem MUST quote at most 40 characters of a name, label, colour or rule from the
  file.
- **FR-010**: Files in the folder that `venue.json` does not list MUST give at most 20 warnings and
  one line with the number left out.
- **FR-011**: The time to check a venue within the limits MUST stay within SC-002, whatever its
  content.
- **FR-012**: An earlier copy that is over a limit MUST be kept as a backup, like a copy that does
  not read.

### Key Entities

- **Limit**: a kind of item, the most of it a venue holds, and the reason for the value.
- **Refusal**: why a venue does not load: here the kind, the count found and the limit.
- **Left-out line**: an entry of the problem list or report with the number of entries not shown.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The large venue of DMX-12 (200 fixtures, 50 profiles, 20 groups, 50 zones) uses at
  most 25 % of each of those four count limits and of the total size limit.
- **SC-002**: A venue at every limit at once, with the content that is slowest to check, loads in
  under 2 s on the venue laptop.
- **SC-003**: A folder over the total size limit is refused in under 100 ms, whatever its size.
- **SC-004**: No file within the size limits makes the studio use more than 512 MB of memory on a
  load or import.
- **SC-005**: The real v1 file and the saved venue folders in the repository give the same venue,
  problems and report as before this feature.

## Assumptions

- Content from outside enters through the folder load and the v1 import. A venue the host sends to
  the output process comes from one of these, over a secured link with its own size limit; the
  output process, the link and the safety check do not change.
- Building a venue in memory has no count limit, because it cannot refuse and the output process
  uses it; an edit past a limit shows at the next save.
- The limits are fixed values, not settings. A larger rig raises them with a code change.
- The rate of 44 Hz with a venue at the limits is not part of this feature.

## Proof *(mandatory, dev-standard preset)*

| ID | How it is proven | Kind (test / manual / review) |
|----|------------------|-------------------------------|
| FR-001 | tests on a sparse oversized folder: refused, and refused when a file grows after the check | test |
| FR-002 | one test per kind on generated folders: at the limit loads, one more is refused | test |
| FR-003 | one test per kind on generated v1 files: at the limit imports, one more is refused; skipped entries count | test |
| FR-004 | the tests of FR-002 and FR-003 compare kind, count and limit in the refusal | test |
| FR-005 | test per kind and for the total: the save fails at step `check` and the earlier save loads equal | test |
| FR-006 | unit tests: 2000 repeated members, 20 and 21 problems, one error after many warnings | test |
| FR-007 | test tagged `safety`: `has_output` of every fixture is the same when errors are cut | test |
| FR-008 | test on a generated v1 file with 200 unknown fields in one profile | test |
| FR-009 | unit tests with 1 MB names for a zone, a colour and a rule | test |
| FR-010 | test with 50 unlisted files | test |
| FR-011 | timing run `limits_timing` on the slowest content per check | manual |
| FR-012 | test tagged `safety`: an earlier copy over a count limit stays as a backup | test |
| SC-001 | unit test that compares the limits with the SC-005 venue of DMX-12 | test |
| SC-002 | timing run `limits_timing`, release build, on the venue laptop | manual |
| SC-003 | timing run `limits_timing` on a sparse folder | manual |
| SC-004 | peak memory of the load and import of hostile files, measured with the example tool | manual |
| SC-005 | the existing tests of `import_v1.rs`, `saved_folders.rs` and `round_trip.rs`, unchanged | test |

## Security & Data *(mandatory, dev-standard preset)*

- **User input** entering the system in this feature: none beyond DMX-12; venue folders and v1
  files get a total size check, count checks and capped problem text.
- **Dangerous operations** reached by that input (network calls, file paths, shell, eval, queries,
  hardware commands): file reads. Guards: size check before the read, a read budget, only regular
  files inside the folder (DMX-12).
- **Secrets and personal data** touched: none
- **New dependencies**: none
