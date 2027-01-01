# Feature Specification: Engine: live control of fixtures and groups

**Feature Branch**: `feat/DMX-15-live-engine`

**Created**: 2026-12-20

**Status**: Draft
**Issue**: DMX-15 (record: `docs/items/DMX-15.md`)
**Work type**: feature
**AI level for this work**: ai-assist

**Input**: User description: "DMX-15: Engine: live control of fixtures and groups. Source: docs/items/DMX-15.md (goal, scope, choices, open questions, acceptance criteria). Spec folder specs/004-DMX-15-live-engine/, Issue field DMX-15, branch feat/DMX-15-live-engine."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Set live values on fixtures, a selection and a group (Priority: P1)

The operator picks one fixture, several fixtures or a group of the venue and sets live values:
dimmer, colour, strobe, shutter, pan and tilt, and any other channel of the profile, custom
channels included. Each value goes to every chosen fixture that has that function. A function a
fixture lacks has no effect on it, and the engine says which fixtures it skipped.

**Why this priority**: Live control is the first use of the studio with real lights; the desktop
UI (DMX-16) and every later source (cues, effects, sound) build on the values of this story.

**Independent Test**: Load a venue with mixed profiles, set values on a fixture, a selection and a
group, and read the requests the engine hands to the output side.

**Acceptance Scenarios**:

1. **Given** a PAR with red, green and blue channels, **When** the operator sets its colour,
   **Then** the next request holds those values on the slots of its colour channels.
2. **Given** a selection of a PAR and a moving head, **When** the operator sets pan, **Then** the
   moving head gets the value and the PAR is named as skipped.
3. **Given** a moving head with fine pan and tilt channels, **When** the operator sets pan to a
   16-bit value, **Then** the coarse and fine slots hold its high and low byte.
4. **Given** a group of the venue, **When** the operator sets its dimmer, **Then** every member with
   a dimmer gets the value.
5. **Given** a custom channel with a label, **When** the operator sets it by its label or number,
   **Then** that slot holds the value.
6. **Given** live values on a fixture, **When** the operator clears them, **Then** its channels
   return to their profile defaults.

---

### User Story 2 - Blackout wins (Priority: P1)

The operator blacks out the output from the engine. While blackout is active, no live value, no
group and no later source lights a fixture. The live values stay as they are; after the release
they go out again through the safety check.

**Why this priority**: Blackout is the safe state of constitution VII; a source that can light a
fixture during a blackout breaks it.

**Independent Test**: Set lit values, trigger blackout, keep changing values, then release, and read
the frames the simulator received.

**Acceptance Scenarios**:

1. **Given** lit live values, **When** the operator triggers blackout, **Then** the next frame on the
   simulator is dark and every frame stays dark while blackout is active.
2. **Given** an active blackout, **When** the operator changes a dimmer, a group or a colour,
   **Then** no frame lights a fixture.
3. **Given** an active blackout, **When** the operator releases it, **Then** the current live values
   go out through the safety check.

---

### User Story 3 - The update loop on the simulator (Priority: P1)

The engine computes every channel of the universe at the output rate, on its own thread, and hands
one request per update to the output side. Only changed channels go to the interface. When the
output falls behind, the rate drops, and it climbs back when the output keeps up. The loop does not
allocate per update, so its timing stays even.

**Why this priority**: Every live value of story 1 reaches a light through this loop; its timing
decides whether movement looks smooth (QA-1, ASR-1, ASR-7).

**Independent Test**: Run the loop against the simulator at 44 Hz with 512 changing channels for
30 s, then with the simulator set to slow, and count overruns, rate and allocations.

**Acceptance Scenarios**:

1. **Given** the default rate, **When** the loop runs for 30 s with 512 changing channels, **Then**
   the simulator records 44 updates per second and 0 overruns.
2. **Given** a value that does not change between updates, **When** the next update goes out,
   **Then** that channel is not among the changed channels the simulator records.
3. **Given** a slow simulator, **When** the output falls behind, **Then** the rate drops until the
   output keeps up, and the engine reports the period in use.
4. **Given** the slow simulator back at normal speed, **When** the output keeps up again, **Then**
   the rate returns to the setting.
5. **Given** the engine stops or its thread hangs, **When** no request comes for the detection
   time of the output side, **Then** blackout follows within 1 s (DMX-14 FR-022).

---

### User Story 4 - Moves in small steps (Priority: P2)

The operator can switch on movement in small steps for the venue. With steps on, a pan or tilt
change goes out as a series of steps, each small enough that the head keeps up on its slowest
axis, so the safety check sees short moves and the beam stays lit where the path is clear. With
steps off, the default, a move goes out in one go and the safety check applies its rule for moves
without steps: dark across a dark zone, a stop at the edge of a keep-out zone.

**Why this priority**: Steps give smoother and safer moves near zones, at the cost of speed on a
slow interface; the choice belongs to the operator (owner, 2026-12-01).

**Independent Test**: With steps on and off, move a simulated head with lag across a dark zone and
toward a keep-out zone, and compare the frames and the head positions.

**Acceptance Scenarios**:

1. **Given** steps on and a head with a known speed, **When** the operator sets a new pan and tilt,
   **Then** each update changes pan and tilt by no more than the head covers in one update on its
   slower axis.
2. **Given** steps on and a profile without a head speed, **When** a move goes out, **Then** the
   steps take the default wait of the fixture for a full travel.
3. **Given** steps off, **When** the operator sets a new pan and tilt, **Then** the request holds
   the target at once and the frames follow the DMX-14 rule for moves without steps.
4. **Given** a new venue, **When** it is created, **Then** steps are off.

---

### User Story 5 - Edit mode and show mode (Priority: P2)

In edit mode the operator sets up the venue: fixtures, patch, profiles, groups, zones and their
settings. In show mode the engine refuses every setup change and names the reason, so a slip during
a show does not re-patch or move a zone. Live control works in both modes.

**Why this priority**: The vision names the two modes; show mode protects a running show from setup
changes.

**Independent Test**: Switch to show mode, try each setup change, then set live values.

**Acceptance Scenarios**:

1. **Given** show mode, **When** a fixture, the patch, a profile, a group or a zone is changed,
   **Then** the engine refuses it, names show mode, and the venue stays unchanged.
2. **Given** show mode, **When** the operator sets live values or triggers blackout, **Then** both
   work.
3. **Given** edit mode, **When** the operator removes a fixture with live values, **Then** its live
   values go and the values of the other fixtures stay.

---

### User Story 6 - The output process and tests end to end (Priority: P1)

The output runs in its own process, as ADR 0003 sets out: it holds the venue, checks every request
and sends checked frames to the simulator. The host with the engine talks to it over a local link.
Integration tests run both processes and prove the engine and the safety check together, also when
the host crashes or hangs.

**Why this priority**: The safety check protects the lights only if every value passes it on the
output side; tests of the two halves alone cannot prove that the whole path holds (owner,
2026-12-20).

**Independent Test**: Start the output process with the simulator and the host with a venue, set
values, kill or freeze the host, and read the frames the simulator recorded.

**Acceptance Scenarios**:

1. **Given** the output process and the host connected, **When** the operator sets a dimmer,
   **Then** the simulator records a checked frame with that value.
2. **Given** a venue with a keep-out zone, **When** the operator aims a head into it, **Then** the
   simulator records the head stopped at the edge of the zone.
3. **Given** a running host, **When** it is killed, **Then** the simulator records blackout at the
   venue's fault stage within 1 s.
4. **Given** a running host, **When** it stops sending without closing the link, **Then** blackout
   follows within 1 s.
5. **Given** an output process without a host, **When** it starts, **Then** it holds normal
   blackout.
6. **Given** a message the output process cannot read, **When** it arrives, **Then** the output
   process refuses it, keeps its last state and the host sees the refusal.
7. **Given** a host connected, **When** a second host tries to connect, **Then** the output process
   refuses it.
8. **Given** a client without the secret of the running output process, **When** it connects,
   **Then** it fails the challenge, is refused and changes nothing.
9. **Given** a watcher connected, **When** it sends a request, a blackout release or a zone
   protection switch, **Then** the output process refuses it and the watcher keeps reading status.
10. **Given** a program that holds the port in place of the output process, **When** the host
    connects, **Then** the program fails the host's challenge and the host reports it and sends
    nothing.

---

### Edge Cases

- A group and a fixture, or two groups, set the same channel: the last change wins within the layer
  (FR-006).
- A venue the output process cannot accept (its own check of the venue fails): it keeps blackout,
  reports the problems to the host, and lights nothing until a venue passes.
- The host restarts after a crash: it connects again and sends the venue; a hard blackout from the
  crash stays until the operator releases it (DMX-14 FR-023).
- The output process crashes: the host reports the lost link and keeps its live values; the
  supervisor that blacks out the port after a crash is a later item (ADR 0003).
- The secret folder or file is readable by others (Linux): the output process refuses to start and
  names the path; the lights stay as the interface holds them, dark at start-up.
- The port is taken by another program: the output process refuses to start and names the port.
- A connection that sends no valid answer within 1 s: closed; it never holds the host slot.
- A watcher that reads slower than the updates: it misses updates; the output thread never waits
  for it.
- The studio closes normally: it sends `Bye`; the lights go to a normal blackout and the heads keep
  their aim; the next studio lifts it with its first request.
- A hard blackout from a crashed host: it stays until the operator releases it, also after the new
  host connects (DMX-14 FR-023).
- The output process restarts: it makes a new secret; a client with the old one fails the
  challenge and reads the file again.
- A request for a universe other than 1: refused with the reason; universe 1 keeps its request.
- A group that names a fixture the venue no longer has: the venue model drops the member on load
  (DMX-12); the engine sets values only on members that exist.
- An empty selection or an empty group: a value set on it changes nothing and the engine says so.
- A value outside 0 to 255 for an 8-bit channel, or outside 0 to 65535 for pan or tilt with fine
  channels: refused at the engine boundary with the reason; earlier values stay.
- A fixture without a fine channel gets a 16-bit pan: only the coarse slot, with the high byte.
- Steps on and a new target before the head reaches the last one: the steps continue from the
  position last sent toward the new target.
- Steps on and blackout: the steps hold; after the release they continue from the position last
  sent.
- A rate setting above 44 Hz or below 1 Hz: refused; the rate stays.
- A venue change in edit mode while steps run: the steps of a fixture whose profile or mounting
  changed stop at the position last sent.
- Steps on and a hard blackout: the blackout sends 0 on every channel; after the release a head
  goes back to its aim in one move. The steps count for the requests of the engine.
- Steps on without fine channels: a head with only coarse channels moves by whole coarse values, and
  one of them can be more than it covers in one update.
- A fixture on a universe other than 1: it gets no output (DMX-14); the engine names it as skipped.
- The clock steps back: an update never waits less than one period; the step size never grows.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The operator MUST be able to choose one fixture, several fixtures or a group of the
  venue as the target of live values.
- **FR-002**: The engine MUST set live values for dimmer, shutter, strobe, colour (red, green, blue,
  white, amber, UV, colour wheel), pan and tilt, and every other channel of the profile by its
  function, custom channels by their label or number.
- **FR-003**: A value MUST go to every target fixture that has its function; a fixture without it
  MUST stay unchanged, and the engine MUST name it as skipped.
- **FR-004**: Pan and tilt MUST accept a 16-bit value: the high byte on the coarse slot, the low byte
  on the fine slot where the profile has one.
- **FR-005**: A value on a group MUST apply to the members of the group in the venue at the time of
  each update; members change only with a venue change.
- **FR-006**: Every source MUST set its values in a priority layer. Per channel, the value of the
  highest layer that sets the channel MUST win; within one layer, the last change MUST win, also
  between a group and a fixture or two groups (owner, 2026-12-20). Live control is the only layer
  in this item; cues and programs add their layers with their items.
- **FR-007**: A channel that no layer sets MUST hold the default of its profile channel. Fixture
  defaults set by the user are DMX-32 (owner, 2026-12-20).
- **FR-008**: The operator MUST be able to clear the live values of a fixture, a selection or a
  group; cleared channels follow FR-007.
- **FR-009**: Blackout from the engine MUST win over every source: while it is active, no frame
  lights a fixture. Live values MUST stay unchanged during blackout and go out through the safety
  check after the release.
- **FR-010**: The engine MUST run its update loop on its own thread, without an async runtime, at the
  configured rate (default 44 Hz, 1 to 44 Hz), and MUST compute every channel of the universe each
  update.
- **FR-011**: The update loop MUST NOT allocate memory per update.
- **FR-012**: The output process MUST find the channels whose value changed since the last frame, so
  that a driver writes only those; in this item the simulator records them, and the DMX4ALL driver
  writes them in its own item. When the output falls behind, the rate MUST drop until it keeps up,
  and MUST return to the setting when it keeps up again. The engine MUST report the period in use.
- **FR-013**: Movement in small steps MUST be a venue setting, off for a new venue and an older venue
  file. With steps on, each update MUST change pan and tilt by no more than the head covers in one
  update on its slower axis, from the head speed of the profile, or from the default wait of the
  fixture for a full travel when the profile has no head speed.
- **FR-014**: With steps off, a pan or tilt change MUST go out in one go, and the engine MUST NOT
  bypass the DMX-14 rule for moves without steps.
- **FR-015**: The engine MUST reach the hardware only through the output process and its safety
  check; it MUST NOT build a frame or link the output or safety code (ASR-3, ADR 0003).
  The output process is part of this item (owner, 2026-12-20).
- **FR-016**: The engine MUST have an edit mode and a show mode. In show mode it MUST refuse every
  change to fixtures, patch, profiles, groups, zones, zone protection, channel limits, the rate and the
  steps setting, with the reason. Live control and blackout MUST work in both modes.
- **FR-017**: A venue change in edit mode MUST drop the live values of removed fixtures and keep
  those of the other fixtures. The engine sends them unchanged; the safety check in the output
  process applies the new channel limits.
- **FR-018**: The engine MUST refuse a value outside the range of its channel and a target that does
  not exist, with the reason, and keep the earlier values.
- **FR-019**: The steps setting MUST be saved and loaded with the venue.
- **FR-020**: A separate output process MUST own the output (the simulator in this item), run the
  output loop on its own thread and check every request with the safety check against the venue it
  holds.
- **FR-021**: The host MUST send the output process the venue at connect and after every venue
  change, then requests, blackout, release and zone protection switches. The output process MUST
  refuse a message it cannot read or that breaks a limit of its size or values, keep its last
  state, and report the refusal to the host.
- **FR-022**: The output process MUST black out at the venue's fault stage at the next update when
  the host's connection closes without `Bye` (a killed or crashed host), and within 1 s when the
  host sends no request for the detection time with the connection open (DMX-14 FR-022). A clean
  stop (`Bye`) MUST give a normal blackout that the first request of the next host lifts. Before
  the first venue and request the output process MUST hold normal blackout (owner, 2026-12-23).
- **FR-023**: Integration tests MUST run the engine in the host and the output process with the
  simulator as two processes, and test live values, blackout, steps, zones and the faults of
  FR-022 end to end on the frames the simulator records.
- **FR-024**: The link between host and output process MUST stay on the local machine: the output
  process MUST listen on the loopback address only and refuse a peer address that is not loopback.
  Listening on any other address needs a new decision record; network clients reach the studio
  through the control surface (constitution VIII), never through the link.
- **FR-025**: Every connection MUST pass a mutual challenge with a secret before any other message:
  the output process proves the secret to the client and the client proves it to the output
  process, each with a new random challenge, so a recorded answer is worth nothing on the next
  connection. The secret MUST never cross the link. A connection without a valid answer within 1 s
  MUST be closed (owner, 2026-12-20).
- **FR-026**: Each connection MUST carry a role that its answer to the challenge covers: host (venue,
  requests, blackout, release, zone protection; one at a time) or watcher (status and checked
  frames, read only; at most 4). The output process MUST refuse every message a role does not
  allow, and a slow watcher MUST NOT delay the output thread.
- **FR-027**: The output process MUST make a new 32-byte random secret at every start and write it
  to a file only the user can read: on Linux in `$XDG_RUNTIME_DIR/dmx-studio/` with mode 0600 for
  the file and 0700 for the folder, refusing to start when they are wider; on Windows in
  `%LOCALAPPDATA%\DMX-Studio\`. The secret MUST NOT appear in logs, reports or messages.
- **FR-028**: Every request MUST carry its universe number, and the output process MUST hold the
  latest request per universe. This item drives universe 1; a request for another universe MUST be
  refused with the reason.
- **FR-029**: After a failed challenge (a wrong answer or none in time) the listener MUST wait 1 s
  before it accepts the next connection. The connected host and watchers MUST NOT be affected
  (owner, 2026-12-28).

### Key Entities

- **Target**: one fixture, a selection of fixtures, or a group of the venue.
- **Live value**: a value for a function or a channel of a target, set by the operator.
- **Selection**: a set of fixtures the operator picked; not saved.
- **Update**: one computation of every channel of the universe, handed to the output side as one
  request.
- **Rate**: the configured updates per second. The **period in use** is the time between two
  updates that the output process keeps up with; it is longer than the setting after a drop.
- **Steps setting**: on or off per venue; off by default.
- **Mode**: edit or show; show refuses setup changes.
- **Priority layer**: the values of one source; per channel the highest layer wins, within a layer
  the last change.
- **Output process**: owns the output, holds the venue, runs the safety check and the output loop.
- **Link**: the local connection between host and output process: venue, requests, blackout,
  release, zone protection, refusals and the period in use.
- **Secret**: 32 random bytes, new at every start of the output process, in a file only the user
  can read; never sent.
- **Role**: host or watcher; fixed at the challenge; decides which messages a connection may send.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: At 44 Hz with 512 changing channels, the loop on the simulator gives 0 overruns over
  30 s on Fedora and on Windows.
- **SC-002**: 0 allocations per update over 10,000 updates with live values, groups, steps and
  blackout.
- **SC-003**: A live value set by the operator reaches the simulator within one update period plus
  the time of the safety check, on the simulator clock.
- **SC-004**: The lateness of each update (time from its due time to its start) is measured on
  Fedora, Windows and the venue laptop over 30 s, and the 99th percentile and maximum are recorded;
  the owner sets the ASR-1 jitter limit from them.
- **SC-005**: The engine time per update with 512 channels and 50 fixtures is measured on the venue
  laptop and recorded next to the safety check time (DMX-31); the owner sets the ASR-7 CPU budget
  from it.
- **SC-006**: With steps on, 0 updates change pan or tilt by more than the head covers in one update,
  over at least 10,000 random moves.
- **SC-007**: The owner reviews the blackout, steps, link and output process code line by line
  before the merge.
- **SC-008**: The time of one request from host to output process is measured with 1 and with 16
  universes per update on Fedora and Windows, and the median and maximum are recorded.

## Assumptions

- The engine drives universe 1 only, like the output side (DMX-14).
- Colour is set per channel (red, green, blue, white, amber, UV) and as a colour wheel value; mixing
  a colour from a colour picker into the channels of each profile belongs to the UI (DMX-16).
- Aiming at a point in the room with the aim maths (DMX-13) belongs to the room view (DMX-17); this
  item sets pan and tilt values.
- The route around a keep-out zone is DMX-18; with steps on, the head stops where the safety check
  stops it.
- The selection lives in the engine and is not saved; groups come from the venue (DMX-12).
- Only one source exists in this item: live control, as one priority layer. Cues, programs,
  effects and sound are later items, and the order of their layers is decided with them; the
  tests of FR-006 use a second layer made for the test.
- The architecture rule for the output process (`ARCH_CMD`, DMX-34) is the owner's change and
  lands before the first code of the output process.
- The output process drives the simulator only; the DMX4ALL driver, the FTDI latency timer (DMX-10)
  and the supervisor are later items.
- One host and one output process run on one machine; the output process starts by hand or from
  the test, and starting it from the host is a later choice.
- The boundary of the link is the user account: a program that runs as the same user can read the
  secret file, as it can read the memory of the studio; no option of the link closes that gap.
- On Windows the folder `%LOCALAPPDATA%` is readable by the user, SYSTEM and administrators by
  default; the output process relies on that default, because checking an access list needs
  `unsafe` code that the workspace forbids. An accepted risk; the owner records it as E-004 in
  `docs/security-exceptions.md`.
- The watcher role exists for later tools (a status view, the supervisor's checks); this item tests
  it with a test watcher only.
- The engine sends a request every update, also when nothing changed, so the output side sees the
  engine alive; the output side decides which channels go to the interface (FR-012).
- The mode is not saved; the studio starts in edit mode.

## Proof *(mandatory, dev-standard preset)*

| ID | How it is proven | Kind (test / manual / review) |
|----|------------------|-------------------------------|
| FR-001 | unit tests: a fixture, a selection and a group as target: `crates/engine/tests/targets.rs`: `a_fixture_a_selection_and_a_group_are_targets` | test |
| FR-002 | unit tests: each function and a custom channel by label and by number reach their slots: `crates/engine/tests/targets.rs`: `each_function_reaches_its_slots`, `white_amber_uv_and_the_other_functions_reach_a_channel` | test |
| FR-003 | unit test: a mixed selection sets the fixtures with the function and names the others: `crates/engine/tests/targets.rs`: `a_mixed_selection_names_the_fixtures_without_the_function` | test |
| FR-004 | unit test: a 16-bit pan and tilt split into coarse and fine; coarse only without a fine channel: `crates/engine/tests/targets.rs`: `pan_and_tilt_split_into_coarse_and_fine` | test |
| FR-005 | unit test: a value on a group follows a change of its members in the venue: `crates/engine/tests/targets.rs`: `a_group_value_follows_a_change_of_its_members` | test |
| FR-006 | unit tests: a higher layer wins per channel; within a layer the last change wins between a group and a fixture and between two groups: `crates/engine/tests/layers.rs`: `a_higher_layer_wins_per_channel`, `within_a_layer_the_last_change_wins`; `crates/engine/tests/targets.rs`: `the_last_set_per_channel_wins` | test |
| FR-007 | unit test: a channel no layer sets holds its profile default: `crates/engine/tests/layers.rs`: `a_channel_no_layer_sets_holds_its_default` | test |
| FR-008 | unit test: clearing a fixture, a selection and a group returns their channels to FR-007: `crates/engine/tests/targets.rs`: `clearing_returns_the_channels_to_the_defaults`, `clearing_one_member_masks_the_group_value_for_it_only` | test |
| FR-009 | test tagged `safety`: during blackout no frame on the simulator lights a fixture for any change; after the release the live values go out: `crates/engine/tests/blackout_safety.rs`; `crates/engine/tests/link_order.rs`: `safety_engine_sends_current_values_right_before_a_release`; `apps/output/tests/end_to_end.rs`: `safety_no_lit_frame_during_engine_blackout_for_any_change`, `safety_live_values_return_after_release` | test |
| FR-010 | test with a fake clock: one request per period at each rate; the loop runs on its own thread: `crates/engine/tests/update_loop.rs`: `one_request_per_period_at_each_rate`; `apps/output/tests/latency.rs` | test |
| FR-011 | test with a counting allocator over 10,000 updates: `crates/engine/tests/no_alloc.rs`, `apps/output/tests/no_alloc.rs` | test |
| FR-012 | tests with the simulator: unchanged channels are not among the recorded changes; a slow simulator lowers the rate and normal speed restores it: `apps/output/tests/rate.rs`; `apps/output/tests/end_to_end.rs`: `a_dimmer_of_the_host_reaches_the_simulator_as_a_checked_frame` | test |
| FR-013 | test tagged `safety`: with steps on, no update moves pan or tilt further than the head covers in one update; default wait without a head speed; off for a new venue: `crates/engine/tests/steps_safety.rs`; `apps/output/tests/end_to_end.rs`: `safety_steps_on_move_near_zones_is_small_steps` | test |
| FR-014 | test tagged `safety`: with steps off, a move across a dark zone and toward a keep-out zone follows the DMX-14 rule on the simulator: `apps/output/tests/end_to_end.rs`: `safety_steps_off_move_across_dark_zone_is_dark`, `safety_steps_off_move_into_keep_out_stops_at_edge`; `crates/engine/tests/steps_safety.rs`: `safety_steps_off_sends_target_at_once` | test |
| FR-015 | `ARCH_CMD` and review: the engine crate does not depend on the output or safety crates | review |
| FR-016 | unit tests: show mode refuses each setup change, the rate included, and keeps live control and blackout: `crates/engine/tests/modes.rs`: `show_mode_refuses_every_setup_change`, `live_control_works_in_both_modes` | test |
| FR-017 | unit test: a removed fixture loses its live values, the others keep theirs: `crates/engine/tests/modes.rs`: `a_venue_change_drops_the_values_of_a_removed_fixture_only` | test |
| FR-018 | unit tests: a value out of range and an unknown target are refused and earlier values stay: `crates/engine/tests/targets.rs`: `a_wrong_value_or_target_is_refused_and_earlier_values_stay` | test |
| FR-019 | round-trip test: the steps setting saves and loads; an older file loads with steps off: `crates/venue/tests/safety_fields.rs`: `every_new_field_comes_back_equal`, `steps_are_in_the_file_only_when_on`, `folders_saved_before_load_with_the_defaults` | test |
| FR-020 | integration test: two processes, every frame on the simulator comes from the safety check: `apps/output/tests/end_to_end.rs`: `a_dimmer_of_the_host_reaches_the_simulator_as_a_checked_frame` | test |
| FR-021 | tests tagged `safety`: the venue at connect and after a change reaches the output process; a broken, oversized or out-of-range message is refused and the last state stays; fuzz test of the message reader: `crates/link/tests/messages_safety.rs`, `fuzz_read.rs`; `apps/output/tests/venue_change_safety.rs`; `apps/output/tests/link_safety.rs`: `safety_broken_messages_are_refused_and_the_state_stays`, `safety_oversized_message_closes_the_host_connection`; `apps/output/tests/end_to_end.rs`: `safety_venue_change_reaches_the_output_process` | test |
| FR-022 | integration tests tagged `safety`: a killed host and a closed connection reach the fault stage at the next update; a silent host within 1 s; `Bye` gives a normal blackout that keeps pan and tilt and lifts at the next host's first request; normal blackout before the first venue and request: `apps/output/tests/faults_safety.rs`; `apps/output/src/output_thread.rs`: `safety_tick_finds_a_silent_host_within_one_second_at_every_period`; `crates/engine/tests/link_order.rs`: `safety_engine_says_bye_when_it_stops_before_the_venue_answer` | test |
| FR-023 | integration tests: live values, blackout, steps and zones end to end on the simulator records: `apps/output/tests/end_to_end.rs`, `faults_safety.rs` | test |
| FR-024 | test: the listener's address is loopback and a peer address that is not loopback is refused; review of every listen call: `crates/link/tests/local_only.rs` (the address rule as a function; its call in `accept` by reading); `TcpListener::bind` occurs once outside tests, in `crates/link/src/server.rs` | test |
| FR-025 | tests tagged `safety`: a wrong secret, a replayed answer, an answer after 1 s and a message before the challenge are refused; a fake output process fails the host's challenge: `crates/link/tests/auth_safety.rs`; `apps/output/tests/link_safety.rs`: `safety_second_host_and_wrong_secret_refused_end_to_end` | test |
| FR-026 | tests tagged `safety`: a watcher's control messages are refused; a second host and a fifth watcher are refused; a watcher that stops reading leaves the tick times unchanged: `crates/link/tests/auth_safety.rs`; `apps/output/tests/link_safety.rs`: `safety_watcher_reads_status_and_frames_and_controls_nothing`, `safety_watcher_that_stops_reading_does_not_delay_the_output_thread` | test |
| FR-027 | tests: a new secret per start; Linux refuses a folder or file with wider permissions; the secret appears in no log line, report or message: `crates/link/tests/secret.rs` (the text of the types and of an error; the log lines by reading); `apps/output/tests/start.rs`: `safety_wide_secret_folder_stops_the_start` | test |
| FR-028 | unit and integration tests: the universe number reaches its slot; universe 2 is refused and universe 1 keeps its request: `crates/link/tests/messages_safety.rs`: `every_message_comes_back_equal`; `apps/output/tests/end_to_end.rs`: `a_request_for_universe_2_is_refused_and_universe_1_goes_on` | test |
| FR-029 | test tagged `safety`: a failed challenge delays the next accept by 1 s; a connected host keeps its timing: `crates/link/tests/auth_safety.rs`: `safety_link_failed_challenge_delays_next_accept`, `safety_link_failed_challenge_leaves_connected_host_alone` | test |
| SC-001 | benchmark at 44 Hz with 512 changing channels for 30 s on Fedora and Windows, overruns printed: `apps/output/tests/timing.rs`: `timing_of_the_loop_with_512_changing_channels` | manual |
| SC-002 | test with a counting allocator, 10,000 updates: `crates/engine/tests/no_alloc.rs` | test |
| SC-003 | test on the simulator clock: time from a live change to the frame: `apps/output/tests/latency.rs`: `a_live_change_reaches_the_output_within_one_update` (one period plus 5 ms, in the median) | test |
| SC-004 | measurement on Fedora, Windows and the venue laptop, recorded in `docs/items/DMX-15.md`: `apps/output/tests/timing.rs`: `timing_of_the_loop_with_512_changing_channels` | manual |
| SC-005 | timing run in release mode on the venue laptop, recorded in `docs/items/DMX-15.md`: `apps/output/tests/timing.rs`: `timing_of_the_engine_with_50_fixtures` | manual |
| SC-006 | property test tagged `safety`, 10,000 cases: `crates/engine/tests/steps_safety.rs`: `safety_steps_never_exceed_slower_axis_per_update` | test |
| SC-007 | owner review of the blackout, steps, link and output process code on the PR | review |
| SC-008 | timing test in release mode on Fedora and Windows, recorded in `docs/items/DMX-15.md`: `apps/output/tests/timing.rs`: `timing_of_the_link_with_1_and_16_universes` | manual |

## Security & Data *(mandatory, dev-standard preset)*

- **User input** entering the system in this feature: live values, targets, the rate, the steps
  setting, mode switches and blackout from the UI (later the API). Each value is checked at the
  engine boundary for range and an existing target (FR-018). Every message on the link is input to
  the output process: it is checked for size, form and range before use (FR-021), and the venue
  passes the venue check there again. The command line of the output process is input too: `--port`
  takes 1024 to 65535, and `--simulator` refuses a records file that exists.
- **Dangerous operations** reached by that input (network calls, file paths, shell, eval, queries,
  hardware commands): hardware output, only through the output process and its safety check
  (FR-015, FR-020); in this item it reaches the simulator only. The link is a local connection
  that the network cannot reach (FR-024); every connection passes a mutual challenge (FR-025) and
  may send only what its role allows (FR-026); zone protection off is accepted only from the host
  role (DMX-14 FR-017).
- **Control surface** (`docs/security/control-surface.md`): the link can change state, so its
  requirements apply (owner, 2026-12-28).
  - CS-1: every connection passes the mutual challenge (FR-025).
  - CS-2: pairing is by user account: only a program that can read the secret file gets in
    (FR-027). A restart of the output process makes a new secret and so revokes every client.
  - CS-3: loopback only (FR-024).
  - CS-4: no HTTP on the link. The first bytes of a browser request fail the length limit, and a
    browser cannot answer the challenge.
  - CS-5: size, form and range checks before use (FR-021).
  - CS-6: a pause of 1 s after a failed challenge (FR-029). A local program or a web page that
    fails on purpose can delay a new host; it never disturbs a connected one, and the output is
    dark while no host is connected.
  - CS-7: the secret is in no log. It is stored readable, not hashed, because HMAC needs the
    secret itself; it is new at every start and only the user can read it (FR-027).
  - CS-8: the safety check runs in the output process, after the challenge and the message checks
    (FR-020).
  - CS-9: a lost host leads to blackout (FR-022).
- **Secrets and personal data** touched: the link secret, made at every start of the output process,
  kept in a file only the user can read (FR-027), never in git, logs, reports or messages.
- **New dependencies**: `hmac` for the challenge and `getrandom` for the secret and the challenges
  (plan, New dependencies); `allocation-counter` is already in the workspace (DMX-14).
