# Research: Limits for venue files from outside

Phase 0 of [plan.md](plan.md). Measured on 2027-01-01 at `a2a1ff1` with a throwaway program against
`crates/venue`, release build, in the cloud container (4 cores, Linux). The venue laptop is not
measured. Profiles are copies of the largest v1 profile (21 channels).

## R-1: What a real rig and a venue at the limits cost

| Venue | Fixtures / profiles / groups / zones | On disk | Load | Save |
|---|---|---|---|---|
| Real venue (`saved-on-linux`) | 3 / 8 / 1 / 0 | 19 KB | not measured | not measured |
| Large venue of DMX-12 SC-005 | 200 / 50 / 20 / 50 | 240 KB | 1.3 ms | 13 ms |
| Ten times the fixtures | 2000 / 100 / 200 / 200 | 1.4 MB | 9 ms | 26 ms |
| Every proposed count | 2048 / 256 / 256 / 256 | 1.9 MB | 13 ms | 55 ms |

- **Decision**: 2048 fixtures; 256 each of profiles, groups and zones; 16 MiB in total.
- **Reason**: each count is at least five times the large venue. The output drives one universe,
  which holds at most 512 fixtures of one channel; 2048 leaves room for four such universes. A
  venue at every count uses 12 % of 16 MiB, so the size limit never stops a venue the counts allow
  with normal content. The link to the output process carries a venue of at most 16 MiB
  (`crates/link`, `MAX_FILE_BYTES`), so a larger folder could load and never reach the output.
- **Alternatives**: 4096 files as the only limit (today: up to 64 GiB); 1 GiB or 64 MiB in total
  (the link refuses such a venue); 512 fixtures (blocks a second universe).

## R-2: Content that is slow within the counts

| Content | Today | Cause |
|---|---|---|
| 256 zones of 1024 points, 2048 fixtures beside them | 6.0 s | crossing check per outline; distance of each fixture to each edge |
| 16 zones of 1024 points (16 384 points), same fixtures | 0.36 s | same |
| one profile with 512 channels and 1024 program ranges | 38 ms | `program_off_value` scans every range for every value of every channel |

- **Decision**: at most 16 384 outline points in all zones together. Index the program ranges by
  channel before the search. Look profiles up in a map instead of searching per fixture.
- **Reason**: about 190 such profiles fit in 16 MiB, which gives about 7 s (38 ms × 190,
  calculated). 50 zones of 10 points use 3 % of the point limit.
- **Alternatives**: a lower limit per outline (changes the 1024 points the owner chose in DMX-12);
  a bounding box test before the distance (a file can place every fixture inside the box).

## R-3: Lists inside an item

- **Decision**: 512 channels, 512 parts, 512 dark values and 1024 program ranges per profile; 256
  named ranges per channel; 512 limits per fixture; 2048 members per group.
- **Reason**: a profile has at most 512 channels and lists each once; a channel has 256 values, so
  257 ranges always overlap; a fixture has one limit per channel; a group lists each fixture once.
  These limits refuse only lists that already have an error or a warning. Parts, dark values and
  program ranges have no such bound in the model: one part and one dark value per channel, and two
  program ranges per channel, are far above the fixtures in use.

## R-4: Problems

| Content | Today |
|---|---|
| one group with 798 915 repeated members (5.6 MB in the file) | 798 915 warnings, 259 MB of memory |
| one zone with a name of 1 MB over 200 fixtures | the name is copied per fixture: 200 MB of memory |

- **Decision**: 20 errors and 20 warnings per item, then one line with the number left out. Quoted
  text is cut to 40 characters (the rule `short` in `profile.rs` has this length).
- **Reason**: separate counts per level keep an error visible behind many warnings. The list is
  counted while it grows, so memory stays small. Output follows from the full check, before the cut.
- **Import report**: 100 notes per item and list, because a guess left out is not shown again on
  the next load; the real v1 file has 7 skipped and 19 guessed notes in total.
- **Alternatives**: one limit for the whole list (one bad item hides the others).

## R-5: Checking the size before the content

- **Decision**: after `venue.json`, add up the sizes of the listed files from the file system and
  refuse above the limit; then read each file with what is left of the total as its limit.
- **Reason**: the sum costs one call per file and no memory. The read limit covers a file that
  grows after the sum.
- **Files above 16 MiB**: DMX-12 gives an error on that file and loads the rest (test
  `oversized_file_is_an_error_before_parsing`). Such a file is never read and is left out of the
  sum, so that test stays as it is.

## R-6: Memory while parsing

A v1 file of 16 MiB that holds only zeros takes 298 MB and 0.25 s: the import parses to untyped
values. `venue.json` is parsed the same way. The spec accepts up to 512 MB (SC-004).

- **Alternatives**: a lower limit for v1 files (they carry shows and sound settings, whose size is
  not known); a typed v1 parser (a rewrite of the import).
