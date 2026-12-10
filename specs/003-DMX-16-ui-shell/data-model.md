# Data model: Desktop UI shell (DMX-16)

The venue types come from `crates/venue` (DMX-12) unchanged. This item adds the types of the
workspace and the session, all in `crates/ui`.

## Panel

A part of the workspace, stored by name.

| Value | Name in `layout.json` | First-start place |
|---|---|---|
| `PatchList` | `patch_list` | left, 30 % of the width |
| `FixtureProperties` | `fixture_properties` | right, 30 % of the width |
| `LiveControls` | `live_controls` | centre |
| `Problems` | `problems` | below the centre, 25 % of the height; opened there whenever a venue with problems opens and the panel is closed (FR-004) |

- A name the app does not know is dropped when the layout loads (FR-006); a panel stored twice
  comes back once (main dock, then floating windows, then own windows).
- A panel is in at most one place: the dock, or one separate window (an "own window" in plan and
  tasks).
- Every panel, docked or separate, keeps a minimum size of 240 × 160 points.

## Layout (`layout.json`)

| Field | Type | Rule |
|---|---|---|
| `format_version` | integer | `1`; any other value: first-start layout and a notice |
| `dock` | tree of tab groups and splits (contracts/ui-crate.md "`layout.json`") | tabs, splits, fractions and floating windows inside the main window; rebuilt through egui_dock's split calls; a fraction outside 0.05 to 0.95 is brought into that range |
| `own_windows` | list of `OwnWindow` | panels in separate system windows |
| `last_venue` | path or `null` | the folder opened or saved last (FR-008) |

- File size limit 1 MiB; strict parsing (`deny_unknown_fields` on the app's own types).
- Written when the app closes, and after a panel moves into or out of a separate window, through a
  temporary file and a rename, so a stopped write leaves the earlier file.
- The main window's size, position and maximised state are in eframe's file in the same folder
  (research R-2).

### OwnWindow

| Field | Type | Rule |
|---|---|---|
| `panel` | Panel name | unknown: dropped |
| `size` | width, height in points | at least the panel minimum (240 × 160) |
| `position` | x, y in points, or `null` | `null` on Wayland; restored where the system allows (R-4) |

## Settings (`settings.json`)

| Field | Type | Rule |
|---|---|---|
| `format_version` | integer | `1`; any other value: defaults and a notice |
| `blackout_key` | key name and modifiers (`{ "key": "Escape", "ctrl": false, "alt": false, "shift": false }`) | default Escape; a typing key without Ctrl or Alt is refused on input and replaced by Escape on load (FR-020) |

- Size limit 64 KiB; strict parsing; written through a temporary file and a rename when the
  operator changes a setting.
- Kept apart from `layout.json`: a broken layout never resets the blackout key, and a reset of the
  settings never moves the panels.

## Session

The state of one running app.

| Field | Type | Rule |
|---|---|---|
| `folder` | path or none | the open venue folder; none for a new venue that was never saved |
| `parts` | `venue::VenueParts` | the edit copy |
| `venue` | `venue::Venue` | `Venue::build(parts)` after every change (FR-010) |
| `load_problems` | list of `venue::Problem` | problems of the last load that a build does not give again (file problems); cleared by the reload after a save |
| `changed` | bool | set by every edit; cleared by save, discard and open (FR-012) |
| `selection` | list of fixture identifiers | patch list and problems set it; fixture properties edit the first; live controls show all |
| `field_errors` | map from field to text | a typed value that does not parse (letters in an address); `parts` keeps the last value that parsed |
| `controls` | Controls | below |
| `notices` | list of text | one-time messages: layout reset, last venue missing, backup made |

### State changes

- **Open** (a folder): `venue::load`; on `Refused`, the session keeps the earlier venue and shows the
  reason with the folder. On success: `parts` from `venue.parts()`, `changed` false, selection empty.
- **New**: `parts` with the identifier and name the operator types, no profiles or fixtures, a
  room of 8 m × 6 m × 3 m with a rectangular floor, and an empty zone list; `changed` true.
- **Edit**: change `parts`, rebuild `venue`, set `changed`.
- **Save** (to `folder` or a chosen folder): `venue::save`; on `SaveError` the session stays
  changed and shows the step and the folder. On success: load the folder again (problems match the
  disk), `changed` false, and a notice when a new `<name>.backup-<seconds>` sibling appeared
  (DMX-24).
- **Close, open another or new** while `changed`: ask save, discard or cancel; cancel keeps
  everything.
- **Start**: `StudioUi::new` opens `last_venue` from the layout; a missing or refused folder gives
  no venue and a notice naming the folder.

## Controls

| Field | Type | Start value | Changed by |
|---|---|---|---|
| `blackout` | bool | `false` | the blackout key from Settings (on) and the button (on and off) |
| `zone_protection` | bool | `true`, never stored | the switch; off only after a confirmation |

The engine (DMX-15) reads this struct; `crates/ui` has no rule that acts on it (FR-016).

## Fixture edits (FR-010)

| Field of `venue::Fixture` | Widget | Parse rule before the venue check |
|---|---|---|
| `name` | text | any text |
| `profile` | list of the venue's profiles | an identifier from `parts.profiles` |
| `address.universe`, `address.channel` | number fields | whole numbers 0 to 65535; the venue check gives the range problems |
| `position.x`, `.y`, `.z` | number fields, metres | finite numbers |
| `orientation.yaw_deg`, `.pitch_deg`, `.roll_deg` | number fields, degrees | finite numbers |
| `invert_pan`, `invert_tilt` | check boxes | — |
| `pan_offset_deg`, `tilt_offset_deg` | number fields | finite numbers |

- **Add fixture**: a new identifier (`fixture-<n>`, the first free `n`), the first profile, the
  first free address after the last fixture, position at the room centre on the floor.
- **Remove fixture**: also removes it from every group.
- **Group members**: a check box per group in the fixture properties.
