# TODO — DMX Studio

The issue tracker for this project. Every change belongs to one item. Agents may add items
(status `todo`) with the ID `DMX-?`; a person gives the number on `dev` (two branches
can't take the same one; CI `todo-ids` checks it). Only a person changes an item to `done` or
removes it.

From DMX-10 on, and for DMX-4 and DMX-5, each item has a record `docs/items/DMX-<n>.md` (from
`docs/items/template.md`): research, choices, spec, acceptance criteria and the PR text.
Every commit updates the "Next" section of its record, even when the next step is only a check,
so that a new session on another machine continues from the repository alone.

**Next free number: DMX-19**

| ID | Type | Title | Status | Level | Time-box | Notes |
|----|------|-------|--------|-------|----------|-------|
| DMX-1 | chore | Set up the repository from dev-standard | done | ai-assist | | day 0 |
| DMX-2 | chore | Write the product vision (`docs/product/vision.md`) | done | ai-assist | | |
| DMX-3 | chore | Assess the idea (`/speckit-assess-*`) and research the options | done | ai-assist | | before the stack |
| DMX-4 | chore | Decide the stack (`docs/decisions/0002-choose-the-stack.md`) | todo | ai-assist | | then add the stack layer |
| DMX-5 | chore | Add the stack layer (`docs/process/stack-layer.md`, skill `/stack-layer`) | todo | ai-assist | | after DMX-4 is accepted; again when the code grows |
| DMX-6 | chore | Review the research after the first working build (playbook step 14) | todo | ai-assist | | update the ASRs, retrospective for a remake, concerns that came up, stale notes |
| DMX-7 | chore | Spike: measure throughput and latency of the DMX4ALL Mini-USB at show load, and update-loop jitter of .NET and Rust on Windows | done | agentic | 1 day | `spike/DMX-7-dongle-throughput`; findings in `docs/research/stack-output-engine-safety.md` |
| DMX-9 | chore | Spike: 3D room view with picking in Avalonia and in egui, side by side | done | agentic | 2 days | `spike/DMX-9-3d-view`; findings in `docs/research/stack-ui.md` |
| DMX-8 | chore | Spike: audio loopback capture on Windows and Linux with cpal (Rust) and NAudio plus a Linux library (.NET) | done | agentic | 1 day | `spike/DMX-8-audio-loopback`; findings in `docs/research/stack-audio.md` |
| DMX-10 | feature | Set or check the FTDI latency timer (1 ms) when the output opens the port, on Windows and Linux | todo | ai-assist | | dongle code; at the 16 ms default half the 44 Hz updates are late (DMX-7) |
| DMX-11 | chore | Safety design: supervisor and port ownership when the host hangs (ASR-11) | todo | ai-assist | | before output code; test on Windows and Linux |
| DMX-12 | feature | Venue model: fixtures, patch, groups, room, save and load | todo | ai-assist | | `docs/items/DMX-12.md`; first, after DMX-5 |
| DMX-13 | feature | Aim maths: from a point in the room to pan and tilt | todo | ai-assist | | `docs/items/DMX-13.md`; after the venue model |
| DMX-14 | feature | Safety check and simulated output | todo | ai-assist | | `docs/items/DMX-14.md`; after the aim maths |
| DMX-15 | feature | Engine: live control of fixtures and groups | todo | ai-assist | | `docs/items/DMX-15.md`; after the safety check |
| DMX-16 | feature | Desktop UI: windows, fixtures and live control | todo | ai-assist | | `docs/items/DMX-16.md`; docking test after DMX-5, the rest after the engine |
| DMX-17 | feature | 3D room view with aiming and zones | todo | ai-assist | | `docs/items/DMX-17.md`; after the desktop UI |
| DMX-18 | feature | Route around keep-out zones | todo | ai-assist | | `docs/items/DMX-18.md`; after DMX-15 |
| DMX-? | chore | Report the dev-standard gaps found in DMX-5 | todo | ai-assist | | `docs/items/draft-standard-gaps.md` |

- **Type**: feature, bug, release, chore, docs. **Status**: todo, doing, review, done, dropped.
- **Time-box**: for research and spike items, how long they may take (`4h`, `2 days`); at the box the
  work stops and hands over, or a person extends it on purpose.
- **Level**: from the work type (AGENTS.md section 2); a bug can be set to `ai-assist` when escalated.
- Branch: `<type>/DMX-<n>-<slug>`; commit scope: `DMX-<n>`.
