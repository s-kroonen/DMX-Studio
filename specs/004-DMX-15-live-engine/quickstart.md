# Quickstart: verify DMX-15

Prerequisites: `scripts/setup` once per clone; on Windows run the scripts with Git Bash.

## Tests

```bash
cargo test -p engine -p link -p output-process --locked   # unit, integration with two processes
scripts/check safety                                      # blackout, steps, link and fault tests
scripts/check architecture                                # ARCH_CMD: engine and link without safety and output
cargo test -p link --locked --test fuzz_read -- --ignored # fuzz of the message reader
```

Expected: every test passes; `faults_safety` shows blackout on the records within 1 s after a
killed host, a silent host and a closed link; `auth_safety` refuses a wrong secret, a replayed
answer, a late answer and a fake output process.

## Run by hand

```bash
cargo run -p output-process -- --port 47615 --simulator target/records.jsonl
```

The output process refuses a records file that exists: remove the one of an earlier run first.

Expected: the records file starts with normal blackout frames, and the secret file exists (Linux:
`ls -l $XDG_RUNTIME_DIR/dmx-studio/` shows `drwx------` and `-rw-------`). Then run a test host
session from the integration tests (`cargo test -p output-process --test end_to_end -- --nocapture`) against the
same port and watch the frames change; stop the output process with Ctrl+C.

## Measurements (SC-001, SC-004, SC-005, SC-008)

```bash
cargo test -p output-process --release --locked --test timing -- --ignored --nocapture
```

Run on Fedora, Windows and the venue laptop on mains power. Record in `docs/items/DMX-15.md`: the
overruns over 30 s (target 0), the 99th percentile and maximum lateness per system, the engine
time per update with 50 fixtures, and the link time per request with 1 and 16 universes. The owner
sets the ASR-1 jitter limit and the ASR-7 CPU budget.

## Before the PR

```bash
scripts/check all
```
