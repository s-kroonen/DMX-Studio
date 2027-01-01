# Contract: additions to `crates/venue` (DMX-29)

Every existing signature stays. Additions:

```rust
pub const MAX_VENUE_BYTES: u64;
pub const MAX_FIXTURES: usize;       // with the other constants of data-model.md
pub const MAX_PROBLEMS_PER_ITEM: usize;
pub const MAX_NOTES_PER_ITEM: usize;

pub enum Refused {
    // …existing variants
    TooMany { what: String, found: usize, limit: usize },
}
```

- `load` and `import_v1` return `Refused::TooMany` for a count above its limit, and `load` returns
  `Refused::TooLarge` with the folder as `file` above `MAX_VENUE_BYTES`.
- `save` returns `SaveError` with step `check` for the same limits; nothing on disk changes.
- `Venue::build` still always gives a venue and applies no count limit. Its problem list is capped
  per item and level; `has_output` follows from the full check.
- `Refused` gains a variant: a `match` without a wildcard needs one more arm. No code in `dev` or
  on `feat/DMX-16-ui-shell` (at `66cec71`) matches on it.
- `VenueProblems` of the link reports the length of the capped list. Its format does not change.
