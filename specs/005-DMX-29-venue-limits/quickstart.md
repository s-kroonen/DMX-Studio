# Quickstart: verify DMX-29

```bash
cargo test -p venue --locked                                                            # every limit, at and above
scripts/check safety                                                                    # output with a cut list, backup of a copy over a limit
cargo test -p venue --release --locked -- --ignored limits_timing --nocapture           # SC-002, SC-003
/usr/bin/time -v cargo run --release -p venue --example venue_check -- import <v1 file>  # SC-004: peak memory
scripts/check all
```

Expected: a venue at each limit of [data-model.md](data-model.md) loads and one item more is
refused with kind, count and limit. `limits_timing` prints under 2 s for the slowest venue and under
100 ms for the oversized folder; on the venue laptop, set `TMPDIR` to a folder on the SSD.
