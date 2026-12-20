# Quickstart: verify DMX-14

Run from the repository root, on Windows and on Fedora.

## Tests

```bash
cargo test -p safety -p output --locked          # unit, property and compile-fail tests
cargo test -p venue --locked                     # the new format fields and checks
scripts/check safety                             # every test whose name contains `safety`
scripts/check test                               # the whole workspace, with doc tests
```

Expected: every test passes; `scripts/check safety` lists the new `safety` tests of
`crates/safety` and `crates/output` (FR Proof table in [spec.md](spec.md)).

## Architecture rule

Run the `ARCH_CMD` of [research.md](research.md) R-13 by hand before the owner puts it in
`project.config`:

```bash
bash -c '<the ARCH_CMD line>' && echo pass
```

Then add a throwaway crate `crates/arch-probe` that depends on `output` (a crate that `output`
itself depends on would form a cycle, and the command would fail for the wrong reason), run it
again: it must fail. Repeat with a dependency on `safety` alone: it must fail. Remove the crate.

## Timing (SC-005)

```bash
cargo test -p safety --release --locked --test timing -- --ignored --nocapture
```

Expected: the printed time for one frame with 50 moving heads and 50 zones stays under 5 ms on the
venue laptop; the target is 2 to 3 ms. The time goes into `docs/items/DMX-14.md`.

## Format

```bash
cargo test -p venue --locked --test saved_folders --test round_trip
```

Expected: the folders saved by DMX-12 and DMX-13 load and save byte for byte the same; a venue with
the new fields comes back equal.

## Everything

```bash
scripts/check all
```
