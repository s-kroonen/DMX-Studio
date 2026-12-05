# Quickstart: validate the venue model (DMX-12)

Prerequisites: Rust toolchain from `rust-toolchain.toml`; `bash scripts/setup` run once.

| Step | Command | Expected |
|---|---|---|
| Unit, round-trip, save and import tests | `cargo test -p venue --locked` | all pass; the import test reads `docs/research/previous-version/venue-config-2026-11-26.json` |
| Safety tests | `scripts/check safety` | the output-off tests (names contain `safety`) are listed and pass |
| Fuzz, short | `FUZZ_SECONDS=30 scripts/check fuzz` | no panic |
| Fuzz, SC-003 | `FUZZ_SECONDS=600 scripts/check fuzz` | no panic in 10 minutes; result in the handover |
| Large venue timing (SC-005) | `TMPDIR=$PWD/target/disk-tmp cargo test -p venue --release --locked -- --ignored large_venue_timing --nocapture` on the venue laptop | save and load each under 1 s; times printed; the folder `venue-test-*-large-*` appears in `target/disk-tmp` |
| Everything CI runs | `scripts/check all` | pass |

Manual checks, through the example `crates/venue/examples/venue_check.rs`. Each command has a
RustRover run configuration in `.run/` (folder "DMX-12 manual checks"):

| Check | RustRover configuration | Command after `cargo run -p venue --example venue_check --` | Expected |
|---|---|---|---|
| SC-001, on Fedora and Windows | SC-001 import v1 file | `import docs/research/previous-version/venue-config-2026-11-26.json` | 3 fixtures at 1/1, 1/15, 1/29 with output on, 8 profiles, 6 skipped parts, the guessed values, 0 problems |
| SC-007, on Windows | SC-007 save on Windows | `save <v1 file> crates/venue/tests/data/saved-on-windows/papa-kamer` | the folder holds `venue.json`, `room.json`, `fixtures.json`, `groups.json`, `zones.json`, `profiles/` |
| SC-007, on Fedora | SC-007 compare folder saved on Windows (run on Linux) | `compare crates/venue/tests/data/saved-on-windows/papa-kamer <v1 file>` | "equal: the loaded venue matches the import, no extra problems", exit code 0 |
| SC-007, on Fedora | SC-007 save on Linux | `save <v1 file> crates/venue/tests/data/saved-on-linux/papa-kamer` | the same files |
| SC-007, on Windows | SC-007 compare folder saved on Linux (run on Windows) | `compare crates/venue/tests/data/saved-on-linux/papa-kamer <v1 file>` | "equal: …", exit code 0 |
| SC-005, on the venue laptop | SC-005 large venue timing (release) | (a `cargo test` command, see the table above) | save and load each under 1 s |

The timing test saves into the temporary folder of the system. On Fedora that is `/tmp`, a RAM disk
(tmpfs), which leaves out the disk flushes: save 0.7 ms there against 55 to 76 ms on the SSD. `TMPDIR`
moves the folder to `target/disk-tmp` on the disk; the RustRover configuration sets it. Windows keeps
its temporary folder on the disk and ignores `TMPDIR`.

SC-007 moves the folders through git: a saved folder is committed and pushed on one system and
pulled on the other. `.gitattributes` checks every file out with LF, the line ending the studio
writes, so the checksums hold. A folder edited by hand fails the compare and names the changed file.

Data model: [data-model.md](data-model.md). Folder format and API: [contracts/venue-crate.md](contracts/venue-crate.md).
