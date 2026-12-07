# Quickstart: validate the aim maths (DMX-13)

Prerequisites: Rust toolchain from `rust-toolchain.toml`; `origin/dev` merged into the branch (the
venue crate of DMX-12).

| Step | Command | Expected |
|---|---|---|
| Unit and property tests | `cargo test -p aim --locked` | all pass: mounting, calibration, round trip (10,000 cases), DMX half step |
| Venue round trip with calibration | `cargo test -p venue --locked` | all pass, including a profile with and without `calibration` |
| Safety tests | `scripts/check safety` | the zone tests (names contain `safety`) are listed and pass |
| Timing (SC-005) | `cargo test -p aim --release --locked -- --ignored aim_timing --nocapture` on the venue laptop | 50 heads against 50 zones under 1 ms as the median of 11 passes after a warm-up; times printed |
| Everything CI runs | `scripts/check all` | pass |

Manual check, without a head connected: open the v1 venue, enter the Beamz calibration of
[data-model.md](data-model.md) in its profile, and check that `Head::beam` at pan 0 and tilt 0
points to the front of the housing. The check on a real head stays a known gap (DMX-13 item
record).

Contract: [contracts/aim-crate.md](contracts/aim-crate.md). Maths: [research.md](research.md).
