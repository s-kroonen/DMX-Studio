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

Manual checks:

- SC-001: import the v1 file on Fedora and on Windows; compare the printed report with the expected
  list in the import test.
- SC-007: save a venue folder on Windows, copy it to Fedora, load it, and back; the venues are equal
  and no warning appears.

Data model: [data-model.md](data-model.md). Folder format and API: [contracts/venue-crate.md](contracts/venue-crate.md).
