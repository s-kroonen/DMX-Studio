# Contract: `venue` crate and venue folder (DMX-12)

## Public API of `crates/venue`

```rust
pub fn load(folder: &Path) -> Result<Venue, Refused>;           // problems inside the Venue
pub fn save(venue: &Venue, folder: &Path) -> Result<(), SaveError>;
pub fn import_v1(file: &Path) -> Result<(Venue, ImportReport), Refused>;

impl Venue {
    pub fn build(parts: VenueParts) -> Venue;                   // every check; problems listed
    pub fn problems(&self) -> &[Problem];
    pub fn has_output(&self, fixture: &Id) -> bool;             // R-4
}
```

- `Refused`: `NoMasterFile`, `MasterFile { reason }`, `NewerVersion { found, known }`,
  `PathOutsideFolder { path }`, `TooLarge { file, limit }`, `NotAVenueFile { file, reason }`
  (`import_v1` only), `Io { file, message }`.
- `SaveError { step, path, message }`: the step that failed (check, prepare, write, flush, swap,
  clean up); the previous save stays. Step `check`: the venue holds a value that does not save (a
  number that is not finite) or two profiles with one identifier; the target is neither empty nor
  a venue folder whose `venue.json` lists every file in it; a `.saving` entry holds files that are
  not part of a venue, or a `.previous` entry is not a venue folder; a file above `MAX_FILE_BYTES`
  or more than `MAX_FILES` files. Nothing changes.
- An earlier copy (`.previous`) that holds a file a load cannot read is never removed: save and
  load keep it as `<name>.backup-<seconds>`; save and load never remove a backup. A copy is removed with
  `venue.json` last; a leftover that cannot be removed is a warning on load, not a refusal.
- `load` reads only regular files and follows no link on the way to a listed file; it restores or
  removes a leftover `.saving` (venue files only) or `.previous` (a venue folder) and leaves
  anything else with a warning.
- Limits: `MAX_FILE_BYTES` (16 MiB per file), `MAX_FILES` (4096 entries in `venue.json`, no path
  twice), `MAX_OUTLINE_POINTS` (1024 points per floor or zone outline).
- `Problem`: `level`, `item`, `file`, `reason`; `Display` gives one line for the operator.
- No function panics on any input; every error type implements `std::error::Error` (thiserror for
  the new ones; `AddressError` by hand, unchanged).

## Venue folder, format version 1

UTF-8 JSON, indented with two spaces, LF line endings, ending with a newline. Fields appear in the
order of [data-model.md](../data-model.md); lists are sorted by `id`. Size limit 16 MiB per file.

`venue.json`:

```json
{
  "format_version": 1,
  "id": "papa-kamer",
  "name": "Papa kamer",
  "files": [
    { "path": "fixtures.json", "kind": "fixtures", "sha256": "…" },
    { "path": "groups.json", "kind": "groups", "sha256": "…" },
    { "path": "profiles/generic-rgbw-moving-head-14ch.json", "kind": "profile", "sha256": "…" },
    { "path": "room.json", "kind": "room", "sha256": "…" },
    { "path": "zones.json", "kind": "zones", "sha256": "…" }
  ]
}
```

`profiles/generic-rgbw-moving-head-14ch.json` (shortened):

```json
{
  "id": "generic-rgbw-moving-head-14ch",
  "name": "Generic RGBW Moving Head (14ch)",
  "manufacturer": "Generic",
  "mode": "14ch",
  "source": null,
  "kind": "moving_head",
  "channel_count": 14,
  "channels": [
    { "number": 6, "function": "dimmer", "label": "", "default": 255, "ranges": [
      { "label": "Dimmer", "function": "dimmer", "min": 10, "max": 134 },
      { "label": "Strobe", "function": "strobe", "min": 135, "max": 239 }
    ] }
  ],
  "pan": { "coarse": 1, "fine": 2, "range_deg": 540 },
  "tilt": { "coarse": 3, "fine": 4, "range_deg": 270 },
  "beam": { "shape": "cone", "angle_deg": { "min": 25, "max": 25 }, "margin_deg": 5 },
  "dark": [ { "channel": 6, "value": 0 } ],
  "program_ranges": [ { "channel": 13, "min": 8, "max": 255, "kind": "program" } ],
  "parts": []
}
```

`fixtures.json`, `groups.json`, `room.json` and `zones.json` hold the records of
[data-model.md](../data-model.md) as a JSON list (room: one object).
