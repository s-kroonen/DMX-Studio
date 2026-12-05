# Quickstart: validate the venue model (DMX-12)

Prerequisites: Rust toolchain from `rust-toolchain.toml`; `bash scripts/setup` run once.

| Step | Command | Expected |
|---|---|---|
| Unit, round-trip, save and import tests | `cargo test -p venue --locked` | all pass; the import test reads `docs/research/previous-version/venue-config-2026-11-26.json` |
| Safety tests | `scripts/check safety` | the output-off tests (names contain `safety`) are listed and pass |
| Fuzz, short | `FUZZ_SECONDS=30 scripts/check fuzz` | no panic |
| Fuzz, SC-003 | `FUZZ_SECONDS=600 scripts/check fuzz` | no panic in 10 minutes; result in the handover |
| Large venue timing (SC-005) | `cargo test -p venue --release --locked -- --ignored large_venue_timing --nocapture` on the venue laptop | save and load each under 1 s; times printed |
| Everything CI runs | `scripts/check all` | pass |

Manual checks, through the example `crates/venue/examples/venue_check.rs`. Each command has a
RustRover run configuration in `.run/` (folder "DMX-12 manual checks"):

| Check | RustRover configuration | Command after `cargo run -p venue --example venue_check --` | Expected |
|---|---|---|---|
| SC-001, on Fedora and Windows | SC-001 import v1 file | `import docs/research/previous-version/venue-config-2026-11-26.json` | 3 fixtures at 1/1, 1/15, 1/29 with output on, 8 profiles, 6 skipped parts, the guessed values, 0 problems |
| SC-007, step 1 | SC-007 1 save venue folder | `save <v1 file> target/manual-check/papa-kamer` | the folder holds `venue.json`, `room.json`, `fixtures.json`, `groups.json`, `zones.json`, `profiles/` |
| SC-007, step 2, on the other system | SC-007 2 compare venue folder | `compare target/manual-check/papa-kamer <v1 file>` | "equal: the loaded venue matches the import, no extra problems", exit code 0 |
| SC-005, on the venue laptop | SC-005 large venue timing (release) | (a `cargo test` command, see the table above) | save and load each under 1 s |

SC-007 runs both ways: save on Windows, copy `target/manual-check/papa-kamer` to the same path on
Fedora, compare there; then save on Fedora and compare on Windows. A folder edited by hand fails the
compare and names the changed file.

Data model: [data-model.md](data-model.md). Folder format and API: [contracts/venue-crate.md](contracts/venue-crate.md).
