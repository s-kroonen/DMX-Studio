# Data model: Limits for venue files from outside (DMX-29)

No field of the venue format changes. Public constants of `crates/venue`, in `src/limits.rs`.

## Limits

| Kind | Constant | Value | Reason | Large venue (DMX-12) |
|---|---|---|---|---|
| Bytes of `venue.json` and all files to read | `MAX_VENUE_BYTES` | 16 MiB | the link to the output process carries no more | 240 KB |
| Fixtures | `MAX_FIXTURES` | 2048 | four universes of one-channel dimmers | 200 |
| Profiles | `MAX_PROFILES` | 256 | five times the large venue | 50 |
| Groups | `MAX_GROUPS` | 256 | twelve times the large venue | 20 |
| Zones | `MAX_ZONES` | 256 | five times the large venue | 50 |
| Outline points of all zones together | `MAX_ZONE_POINTS` | 16 384 | 0.36 s to check instead of 6 s | 500 at 10 per zone |
| Members of one group | `MAX_FIXTURES` | 2048 | every fixture once | 200 |
| Channels, parts, dark values of one profile; limits of one fixture | `MAX_CHANNELS` | 512 each | one per DMX channel | 21 |
| Named ranges of one channel | `MAX_RANGES` | 256 | one per DMX value | under 20 |
| Program ranges of one profile | `MAX_PROGRAM_RANGES` | 1024 | two per DMX channel | under 20 |

Unchanged: `MAX_FILE_BYTES` (16 MiB per file), `MAX_FILES` (4096 entries in `venue.json`),
`MAX_OUTLINE_POINTS` (1024 per outline, an error on the zone or room).

A count above its limit refuses the load, the import and the save. The count is the number of
entries in the file, before anything is dropped.

## Caps on lists

| List | Constant | Value | Left-out line |
|---|---|---|---|
| Problems per item and level | `MAX_PROBLEMS_PER_ITEM` | 20 errors, 20 warnings | same item and level: "N more errors on this item are not listed" |
| Files not in `venue.json` | `MAX_PROBLEMS_PER_ITEM` | 20 | warning on the venue with the number |
| Import notes per item and list | `MAX_NOTES_PER_ITEM` | 100 skipped, 100 guessed | a note at the path of the item |
| Text quoted in a problem | – | 40 characters | ends in `…` |

The item of an import note is the list entry its path starts with (`fixture_profiles[3]`,
`room.fixtures[7]`, `groups[2]`), else `room` or the file as a whole.

## Refusal

`Refused::TooMany { what, found, limit }`: `what` names the kind and, for an inner list, the item
("channels of profile generic-par-rgb-4ch"). The total size uses `Refused::TooLarge` with the folder
as `file`.
