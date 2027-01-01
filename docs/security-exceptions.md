# Security exceptions

One register for every accepted finding. Each scanner has its own ignore file; they all point
here, so the reason lives in one place. Review on the end date, or when the dependency changes.

| ID | Finding | Tool entries | Why it does not apply | Owner | Until |
|---|---|---|---|---|---|
| E-000 | Secret-like examples inside vendored rules (`.opengrep/rules/open/`) | `.gitleaks.toml` (path) | Rule files describe secret formats; they are not credentials | maintainer | — |
| E-001 | *(example)* `@grpc/grpc-js` CVE-2026-101916 / GHSA-m9gg-hp2v-232j | `.trivyignore.yaml`, `osv-scanner.toml` | Pulled in by firebase/firestore; the site never imports Firestore and grpc is absent from the bundle | s-kroonen | 2027-02-01 |
| E-002 | *(example)* Firebase web API key in `lib/firebase_options.dart` | `.gitleaks.toml` (path + rule), `.semgrepignore` | Public client config by design; access is controlled by Firebase rules | s-kroonen| — |
| E-003 | opengrep `rust.lang.security.args` in `crates/venue/examples/venue_check.rs` | inline `nosemgrep` on line 23 | A developer tool run by hand: the arguments only name the files the person running it picked; nothing security-related depends on them | s-kroonen | 2027-06-30 |
| E-004 | The output process does not check the access list of the secret folder `%LOCALAPPDATA%\DMX-Studio\` on Windows (DMX-15 FR-027) | none: no scanner reports it | Windows makes the folder readable by the user, SYSTEM and administrators only; checking the list needs `unsafe` code, which the workspace forbids | s-kroonen | 2027-06-30 |
| E-005 | opengrep `rust.lang.security.args-os` in `apps/output/src/main.rs` | inline `nosemgrep` | The program name is skipped and never used; every argument is checked in `args.rs` | s-kroonen | 2027-06-30 |
| E-006 | opengrep `rust.lang.security.current-exe` in `apps/output/tests/common/mod.rs` | inline `nosemgrep` | Test code only: the test starts itself again as the host; nothing security-related depends on the path | s-kroonen | 2027-06-30 |

Rules:

- Match by **path + rule** or by **advisory id**, never by commit fingerprint: those break when history
  or the clone changes.
- No exception without an end date, except public-by-design values (E-002 type).
- An exception is a guardrail change: a human adds it in a reviewed PR.
