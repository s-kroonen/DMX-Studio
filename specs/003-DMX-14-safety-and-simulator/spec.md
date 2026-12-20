# Feature Specification: Safety check and simulated output

**Feature Branch**: `feat/DMX-14-safety-check-and-simulated-output`

**Created**: 2026-12-08

**Status**: Draft
**Issue**: DMX-14 (record: `docs/items/DMX-14.md`)
**Work type**: feature
**AI level for this work**: ai-assist

**Input**: User description: "DMX-14: Safety check and simulated output. Source: docs/items/DMX-14.md (goal, scope, choices, acceptance criteria). Spec folder: specs/003-DMX-14-safety-and-simulator/. Issue: DMX-14."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - No value reaches an output unchecked (Priority: P1)

The engine, a cue, the API or any later source asks for channel values. One safety check turns
the request into a checked frame, and an output accepts nothing else. The check keeps every value
within the limits of its channel, sends nothing for a fixture the venue has switched off, and
treats every value it cannot judge (unknown position, an invalid number, a missing profile) as
unsafe.

**Why this priority**: Every later output item (the engine, the DMX4ALL driver, the output
process) builds on this boundary; without it, no other safety rule can be enforced in one place
(constitution VII, ASR-3).

**Independent Test**: Feed random requests through the check into the simulator and inspect the
frames: every value lies within its limits, switched-off fixtures stay at their dark values, and
code that tries to build a frame without the check does not compile.

**Acceptance Scenarios**:

1. **Given** a request with a value above the limit of its channel, **When** it passes the check,
   **Then** the frame holds the limit and the report names the channel and the limit.
2. **Given** a fixture that the venue has switched off (a faulty profile, a patch overlap),
   **When** a request sets its dimmer to full, **Then** the frame holds the dark values of that
   fixture.
3. **Given** a mounting or profile value that is not a finite number, or a fixture without a
   profile, **When** a request passes the check, **Then** that fixture is dark in the frame and the
   report names the reason.
4. **Given** a request with a value on a slot that belongs to no fixture, **When** it passes the
   check, **Then** that slot is 0 in the frame and the report names the slot.
5. **Given** code outside the safety check that builds a frame for an output, **When** the
   workspace builds, **Then** the build fails.

---

### User Story 2 - Beams stay out of zones (Priority: P1)

The operator draws zones in the room with a rule: dark (the head may pass, the light is off while
the beam can be inside), keep out (the beam never enters, lit or not) or both (keep out, and dark
whenever the beam can be inside). The check tests every frame, and the possible path from the last
position to the new one, against every zone, and applies the strictest rule that touches the beam.
The operator sees which zone acts on which light and why.

**Why this priority**: The zones protect people (an audience, a DJ booth, eyes at a bar); a beam
in a zone is the harm this item exists to prevent (QA-2: 0 beams into a zone in safety tests).

**Independent Test**: Simulated heads with lag and random zones: no frame lights a beam that can
be inside a dark zone, and no frame sends a position that brings the beam inside a keep-out zone.

**Acceptance Scenarios**:

1. **Given** a dark zone between the current and the requested position, **When** the head moves
   in one go, **Then** the light is dark from the first frame of the move until the head has
   surely arrived, and the dark value goes out before the first pan or tilt change.
2. **Given** a requested target inside a keep-out zone, **When** the check runs, **Then** the head
   stops at the closest allowed position on the edge of the zone and the report names the zone.
3. **Given** a zone with the rule "both" and a beam that touches it only during the move, **When**
   the check runs, **Then** the move stays out of the zone and the light is dark for the move.
4. **Given** overlapping dark and keep-out zones, **When** a beam can reach both, **Then** the
   keep-out rule and the dark rule both apply.
5. **Given** a fixture whose profile has no dimmer or shutter, **When** any zone exists, **Then**
   every zone acts as keep out for that fixture; no fixture setting turns it into dark, and only
   zone protection off for the venue or for that fixture lifts it (story 4).
6. **Given** a head whose current beam is inside a keep-out zone and no lit position is safe,
   **When** the check runs, **Then** the light goes dark first and moves only after that.
7. **Given** a fixture with a slow dimmer, **When** a move reaches a dark zone, **Then** the dark
   value goes out early enough that the light is off before the beam can arrive.
8. **Given** a head right after start-up or a reset, **When** a lit request arrives, **Then** the
   light stays dark until the head has surely reached the commanded position.
9. **Given** a route from a route planner that crosses a keep-out zone, **When** the check runs,
   **Then** the move is stopped or dark; the check does not rely on the planner.

---

### User Story 3 - Blackout in two stages (Priority: P2)

The operator, a fault or a stopped source can black out the output. Normal blackout sets the
dimmer, the shutter and the built-in program channels of every fixture to their off values. Hard
blackout sets every channel to 0 and sends the device blackout command. A setting of the venue
chooses which stage a fault uses; a new venue uses hard.

**Why this priority**: Blackout is the safe state of constitution VII; it builds on the checked
frame of story 1.

**Independent Test**: On the simulator, trigger each fault and each stage and read the frames and
commands the simulator received, with their times.

**Acceptance Scenarios**:

1. **Given** a light running a built-in program, **When** normal blackout runs, **Then** its
   dimmer, shutter and program channels hold their off values.
2. **Given** any frame, **When** hard blackout runs, **Then** every channel of the universe is 0, also
   a dimmer or shutter channel whose dark value is not 0 (scenario 8), and the device blackout
   command follows.
3. **Given** a new venue, **When** the simulated output fails, **Then** hard blackout reaches the
   simulator within 1 s.
4. **Given** a venue set to normal blackout on a fault, **When** the request source stops,
   **Then** normal blackout reaches the simulator within 1 s.
5. **Given** blackout is active, **When** any source asks for a lit value, **Then** the frame
   stays dark until blackout is released: by the operator, or, for a normal blackout after a
   stopped source, by the requests coming back (scenario 6).
6. **Given** normal blackout after the request source stopped, **When** requests come back,
   **Then** blackout lifts by itself and the requests go through the check.
7. **Given** hard blackout after the request source stopped, **When** requests come back,
   **Then** blackout stays until the operator releases it.
8. **Given** a fixture whose dimmer is dark at 255, **When** hard blackout runs, **Then** its
   dimmer is 255 and every other channel is 0.

---

### User Story 4 - Zone protection and built-in programs (Priority: P2)

Built-in programs run on the light itself, outside the control of the studio, so the check cannot
keep their beams out of zones. Zone protection is on for the venue and for every fixture by
default. A person on the host can switch it off for the venue, which ignores every zone for every
fixture, or for one fixture, which ignores every zone for that fixture. The choice belongs to the
operator; the studio sets the safest default and warns about every deviation. With zones in the
venue, a program runs on a fixture only when protection is off for the venue or for that fixture.
Channel limits and blackout stay active either way.

**Why this priority**: Built-in programs are common on cheap fixtures; the rule makes the trade-off
explicit and keeps the default safe.

**Independent Test**: Start programs with and without zones and with protection on and off, for
the venue and per fixture; switch protection on or add a zone while programs run.

**Acceptance Scenarios**:

1. **Given** a venue without zones, **When** a program is started, **Then** it runs.
2. **Given** a venue with zones and protection on, **When** a program is started, **Then** it is
   refused and the reason names zone protection.
3. **Given** a running program, **When** protection is switched on or a zone is added, **Then** the
   program stops and the light stays dark until its position is certain.
4. **Given** a new venue or a new fixture, **When** it is created, **Then** zone protection is on;
   only a request from the host switches it off.
5. **Given** zones in the venue and zone protection off for one fixture, **When** that fixture
   aims into a zone, **Then** no zone rule acts on it, a program may run on it, and every other
   fixture keeps its zone rules.
6. **Given** zone protection off for the venue, **When** a fixture without a dimmer or shutter aims
   into a zone, **Then** no zone rule acts on it, keep out included.
7. **Given** zone protection off for the venue or for a fixture, **When** the venue is checked,
   **Then** a warning names the venue or the fixture.

---

### User Story 5 - A simulated output (Priority: P3)

Without an interface, the studio sends frames to a simulator that records them, so the engine, the
UI and the tests can run on any machine. The simulator can be slow, fail and disconnect on request.

**Why this priority**: Stories 1 to 4 are tested on it, and DMX-15 and DMX-16 run on it.

**Independent Test**: Send frames, read them back; switch on slow, fail and disconnect and see the
output report each one.

**Acceptance Scenarios**:

1. **Given** frames sent to the simulator, **When** they are read back, **Then** each frame and
   each device command is there in order, with its time.
2. **Given** the simulator set to fail or disconnect, **When** a frame is sent, **Then** the output
   reports the error and blackout follows (story 3).

---

### Edge Cases

- A zone with an unknown stored rule: the venue model reads it as `both` and warns (DMX-12); the
  check keeps beams out of it and dark.
- A fixture that hangs inside a keep-out zone, or within 5 cm of it: every beam starts in the
  zone, so no position keeps it out. The venue warns and names the zone; the check keeps the
  light dark with "no way out" (owner, 2026-12-09).
- Hard blackout against keep-out: hard blackout sets pan and tilt to 0 like every other channel
  (FR-021), so a beam can cross a keep-out zone while the light is off. Accepted: hard blackout
  is the last resort and stays independent of positions; a normal blackout keeps pan and tilt
  (owner, 2026-12-10).
- A channel limit and a keep-out zone: the limits win; a head with no free position within its
  limits stays dark with "no way out" (owner, 2026-12-10).
- A limit on a program channel that excludes its off value: the venue reports an error and the
  fixture has no output, so blackout and a refused program never send past a limit (owner,
  2026-12-10).
- A head whose possible path touches a dark zone at the very start of a move: dark before the
  first pan or tilt change.
- A request value on a slot that belongs to no fixture: the slot is 0 and the report names it;
  a light patched there without a fixture in the venue gets nothing.
- A beam test that cannot decide hit or miss: a hit (DMX-13, FR-008).
- A re-patch during a normal blackout: a held value that lands on another fixture's dimmer would
  light it, so only an unchanged fixture keeps its held values and every other slot is 0 (FR-020;
  owner, 2026-12-17). A profile edited under the same identifier counts as another profile
  (owner, 2026-12-18).
- A fixture moved or a zone added, moved or changed during a normal blackout: a fixture without
  a dimmer or shutter stays lit, and its held pan and tilt could aim the beam into a zone, so a
  change of its mounting or of the zone rules that act on it gives 0 on its slots (FR-020; owner,
  2026-12-19). Zone protection switched on or off by the venue changes those rules too, for the
  venue and for the fixture, and the protection in force counts, also when switched at the host.
- Zone protection switched on during a latched normal blackout: the held frame stays until the
  release, so a fixture without a dimmer or shutter stays lit at its held aim. A known gap; its
  safe state, with what 0 on pan and tilt does to a lit head, is decided after a test on real
  lights (owner, 2026-12-20).
- A dark value outside its channel limit (a dimmer limited to 20 to 255 with dark value 0): the
  dark value goes out; a blackout and a dark light come before a limit (FR-002; owner,
  2026-12-18).
- A fixture a person switches off on purpose does not exist yet. When it comes, it gets a normal
  blackout for that fixture: dark and program-off values, the rest held within its limits (owner,
  2026-12-18).
- Zone protection switched on after the head moved with protection off: the check knows only the
  pan and tilt last sent, so it holds those until the light is dark (FR-019).
- A program channel value inside a program range on a light with zones and protection on: refused
  like starting a program.
- Two requests in one update for the same channel: the later request wins; the check sees one
  value per channel.
- Hard blackout while the device is disconnected: the hard blackout frame is kept, and the command goes
  out once the device is back.
- A head speed of 0, negative or not a number in a profile: an error in the profile; the fixture
  has no output.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Only the safety check MUST be able to create the frame that an output accepts; any
  other construction MUST fail to compile.
- **FR-002**: The check MUST keep every channel value within the limits of that channel. A
  profile MAY give a minimum and a maximum per channel; a fixture MAY narrow them further and MUST
  NOT widen them. Without limits a channel has its full range. A fixture limit outside the profile
  limit is an error in the fixture, and the fixture has no output. Limits guard what a program
  sends; they never block a blackout or a dark light: a dark value goes out even outside its
  limit, a hard blackout sends 0 on every channel, and where the check cannot keep a value within
  its limits the light goes dark. A normal blackout keeps held values within the limits (owner,
  2026-12-18).
- **FR-003**: A fixture the venue has switched off MUST get its dark values in every frame, and 0
  on its other channels: every reason the venue switches a fixture off is an error or a laser
  (owner, 2026-12-18).
- **FR-004**: An unknown position, a mounting or profile value that is not a finite number in
  range, or a missing profile MUST count as unsafe: the fixture is dark and the report names the
  reason. A slot that belongs to no fixture MUST be 0 in every frame, and a request value on it
  MUST appear in the report.
- **FR-005**: For a dark zone, every frame in which the beam can be inside MUST have the light off;
  the light returns only when the beam is surely out.
- **FR-006**: For a keep-out zone, no frame MUST send a position that brings the beam inside, lit
  or dark.
- **FR-007**: The rule "both" MUST act as keep out plus dark whenever the beam can be inside.
  Overlapping zones MUST give the strictest combined result.
- **FR-008**: The check MUST test the possible path between the last and the new position, with
  pan and tilt at different speeds, against every zone.
- **FR-009**: A move sent in one go whose possible path touches a dark zone MUST be dark from its
  first frame until the head has surely arrived.
- **FR-010**: A target inside a keep-out zone MUST stop at the closest allowed position on the edge
  of the zone, and the report MUST name the zone.
- **FR-011**: The dark value MUST go out early enough for the dimmer response time of the profile,
  so the light is off before the beam can reach a dark zone.
- **FR-012**: A head with an unknown position (start-up, reset) MUST stay dark until it has surely
  reached the commanded position: the travel time from the head speed of the profile, or the
  default wait of the fixture when the profile has no head speed.
- **FR-013**: A fixture whose profile has no dimmer or shutter MUST treat every zone as keep out;
  no fixture or zone setting MUST turn that into dark. Only zone protection off for the venue or
  for that fixture lifts it (FR-017).
- **FR-014**: When no lit position is safe, the light MUST go dark first and move only after that.
- **FR-015**: The check MUST NOT trust a route from a route planner: a route that brings the beam
  into a keep-out zone is stopped or dark.
- **FR-016**: Each frame MUST carry a report of every value the check changed, with the fixture,
  the zone or limit, and the reason.
- **FR-017**: Zone protection exists for the venue and for each fixture, and MUST be on for a new
  venue and a new fixture; only a request from the host switches it off. Off for the venue, no
  zone rule acts on any fixture; off for a fixture, no zone rule acts on that fixture. Channel
  limits and blackout MUST stay active with protection off. The venue check MUST warn about the
  venue and every fixture with protection off.
- **FR-018**: A built-in program MUST start on a fixture only when the venue has no zones, or zone
  protection is off for the venue or for that fixture; otherwise it is refused with the reason.
- **FR-019**: Switching protection on, for the venue or a fixture, or adding a zone, MUST stop the
  running programs it concerns and keep those lights dark until their position is certain.
  Switching protection on MUST start each head it concerns from the pan and tilt last sent, so
  the head moves only after the dark value has acted (FR-009, FR-011).
- **FR-020**: Normal blackout MUST set the dimmer, the shutter and the program channels of every
  fixture to their off values. A venue change during a normal blackout MUST keep the held value
  of a slot only where the same fixture, with a profile of the same content, the same address,
  the same mounting, the same zone rules and output in both venues, owns it, within the new
  channel limits; every other slot MUST be 0, and the off values of the new venue apply (owner,
  2026-12-17 and 2026-12-19). The zone rules are the shape and rule of each zone that acts on the
  fixture, in venue order: none while zone protection is off for the venue or the fixture.
- **FR-021**: Hard blackout MUST set every channel of the universe to 0 and MUST send the device
  blackout command, the same as the supervisor, which holds no profiles (ADR 0003; owner,
  2026-12-10). Dark values that differ from 0 belong to the normal blackout.
- **FR-022**: A failed output or a stopped request source MUST lead to blackout within 1 s, at the
  stage the venue sets for faults; a new venue sets hard.
- **FR-023**: While blackout is active, no source MUST light a fixture until it is released. The
  operator releases a blackout; a normal blackout caused by a stopped request source lifts by
  itself when requests come back; every other fault waits for the operator.
- **FR-024**: The simulator MUST record every frame and device command in order with its time, and
  MUST be able to be slow, fail and disconnect on request.
- **FR-025**: The channel limits of profiles and fixtures, the zone protection of the venue and
  of each fixture, the blackout stage for faults, the head speed of a profile, the dimmer response
  time of a profile and the default wait of a fixture MUST be saved and loaded with the venue.
- **FR-026**: The check MUST use the beam and zone functions of the aim maths (DMX-13); no second
  zone test exists.

### Key Entities

- **Request**: channel values for fixtures from a source, before the check.
- **Checked frame**: the values of one universe after the check; only the check creates one.
- **Check report**: per frame, each changed value with the fixture, the zone or limit and the
  reason.
- **Zone rule**: dark, keep out or both; from the venue model.
- **Head state**: last commanded position, whether it is certain, and the time it is surely
  reached.
- **Blackout stage**: normal or hard; the venue setting for faults, hard by default.
- **Zone protection**: on or off for the venue and per fixture, on by default; off means no zone
  rule acts.
- **Channel limits**: minimum and maximum per channel; defaults in the profile, narrowed per
  fixture, never widened.
- **Head speed and dimmer response time**: per profile, optional.
- **Default wait**: per fixture, used when the profile has no head speed.
- **Simulator**: an output that records frames and commands and can be slow, fail or disconnect.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Over at least 10,000 random requests, zones, mountings and moves on simulated heads
  with lag, 0 frames light a beam that can be inside a dark zone, and 0 frames send a position that
  brings a beam inside a keep-out zone.
- **SC-002**: Over at least 10,000 random requests, 0 values leave the limits of their channel.
- **SC-003**: Every simulated fault (output failure, disconnect, stopped source) reaches blackout
  on the simulator within 1 s, in every run.
- **SC-004**: Every value the check changes appears in the report with a reason the operator can
  read, in every safety test.
- **SC-005**: The check of one frame with 50 heads and 50 zones takes under 5 ms on the venue
  laptop, so it fits in one update at 44 Hz; the target is 2 to 3 ms, to leave room for the
  engine (DMX-15). The measured time is recorded.
- **SC-006**: The owner reviews the safety code line by line before the merge.

## Assumptions

- The check is a library in this item, tested on the simulator. ADR 0003 places it in the output
  process; that process, the supervisor and the DMX4ALL driver are later items. The device
  blackout command is tested on the simulator only.
- The new stored values (FR-025) extend the venue format of DMX-12; an older venue file without
  them loads with the defaults: protection on for the venue and every fixture, hard blackout on a
  fault, no head speed, no dimmer response time.
- Default wait of a fixture without a head speed: 3 s; the operator changes it per fixture once
  measured on the real head.
- Without a dimmer response time in the profile, the dark value goes out two updates before the
  first pan or tilt change: one for a late dark frame, one for the dimmer (owner, 2026-12-10).
  With a response time, the move waits one update plus that time.
- The off value of a program channel is a value outside every program range of that channel:
  the channel default when it lies outside, otherwise the lowest such value.
- Hard blackout covers all 512 channels of the universe, patched or not, all at 0 (owner,
  2026-12-10).
- Movement in small steps is off by default and belongs to the engine (DMX-15); this item checks
  each step like any other move.
- The route around a keep-out zone is DMX-18; until it exists, the head stops before the zone.
- The two DMX-12 profile bugs (unknown v1 `fixture_type`, contradictory profile values) are
  separate items after this one (owner, 2026-12-08).
- The supervisor's blackout (0 on every slot and the device command, FR-021) is built with the
  supervisor, a later item; this item tests the output process side on the simulator.
- Before the first request the output sends normal blackout, which the first request lifts
  (owner, 2026-12-09).
- At start-up nothing was sent yet, so no pan and tilt can be held: the first move goes out at
  once, dark until the head has surely arrived (owner, 2026-12-09).
- Without zones, or with zone protection off, pan and tilt pass after the limits and no light
  waits dark for an unknown position (owner, 2026-12-09).
- The output drives universe 1 only; the venue warns for a fixture on another universe, which
  gets no output (owner, 2026-12-09).

## Proof *(mandatory, dev-standard preset)*

| ID | How it is proven | Kind (test / manual / review) |
|----|------------------|-------------------------------|
| FR-001 | compile-fail test: a frame built outside the check does not compile; `ARCH_CMD` | test |
| FR-002 | property test tagged `safety`: random values stay within the profile and fixture limits; a fixture limit wider than the profile limit is an error and the fixture has no output; a dark value outside its limit goes out in a normal blackout and at an unknown position | test |
| FR-003 | test tagged `safety`: a switched-off fixture gets its dark values and 0 on its other channels for any request | test |
| FR-004 | tests tagged `safety`: unknown position, a mounting value that is not a finite number and a missing profile give a dark fixture and the reason; a slot without a fixture stays 0 and is reported | test |
| FR-005 | property test tagged `safety`: dark zones on simulated heads with lag | test |
| FR-006 | property test tagged `safety`: keep-out zones, lit and dark | test |
| FR-007 | property test tagged `safety`: "both" and overlapping zones give the strictest result | test |
| FR-008 | property test tagged `safety`: possible path with pan and tilt at different speeds | test |
| FR-009 | test tagged `safety`: a move in one go across a dark zone is dark for the whole move | test |
| FR-010 | test tagged `safety`: a target in a keep-out zone stops at the closest edge, with the zone named | test |
| FR-011 | test tagged `safety`: a slow dimmer on a simulated head is off before the beam reaches a dark zone | test |
| FR-012 | test tagged `safety`: start-up and reset stay dark for the travel time, and for the default wait without a head speed | test |
| FR-013 | tests tagged `safety`: a fixture without a dimmer or shutter treats every zone as keep out; only protection off for the venue or the fixture lifts it | test |
| FR-014 | test tagged `safety`: no lit safe position, dark before any move | test |
| FR-015 | test tagged `safety`: a planted wrong route is stopped or dark | test |
| FR-016 | unit test: the report names the fixture, the zone or limit and the reason | test |
| FR-017 | tests tagged `safety`: protection on by default for the venue and each fixture, off only from the host, no zone rule with it off, limits and blackout active with it off; warning test for each one switched off | test |
| FR-018 | test tagged `safety`: a program starts without zones or with protection off for the venue or the fixture, and is refused otherwise | test |
| FR-019 | test tagged `safety`: protection on or a new zone stops programs; lights stay dark until the position is certain; protection on does not move a lit head back to its position from before protection went off | test |
| FR-020 | test tagged `safety`: normal blackout sets dimmer, shutter and program channels to their off values; a venue change during a normal blackout keeps held values only for an unchanged fixture and sends 0 on every other slot: a re-patched fixture, a fixture without output, a profile with other content, a moved fixture, a zone added, moved or with another rule, zone protection of the venue or the fixture switched on or off, protection switched at the host; the same zones keep the held values; held values come back within the new limits | test |
| FR-021 | test tagged `safety`: hard blackout gives 0 on every slot, a dimmer whose dark value is 255 included, then the device blackout command | test |
| FR-022 | test tagged `safety`: each fault reaches the venue's stage within 1 s; hard on a new venue | test |
| FR-023 | tests tagged `safety`: no lit value during blackout until it is released; normal after a stopped source lifts when requests return; hard and other faults wait for the operator | test |
| FR-024 | unit tests: frames and commands in order with times; slow, fail and disconnect | test |
| FR-025 | round-trip test: the new values save and load; an older file loads with the defaults | test |
| FR-026 | review: the check calls `crates/aim` for beams and zones; no other zone test | review |
| SC-001 | property tests tagged `safety`, 10,000 cases each | test |
| SC-002 | property test tagged `safety`, 10,000 cases | test |
| SC-003 | tests tagged `safety` per fault, time measured on the simulator clock | test |
| SC-004 | review: every safety test checks the report of each changed value | review |
| SC-005 | timing test in release mode on the venue laptop, times printed against 5 ms and the 2 to 3 ms target | manual |
| SC-006 | owner review of the safety code on the PR | review |

## Security & Data *(mandatory, dev-standard preset)*

- **User input** entering the system in this feature: requests from the engine, the UI and later
  the API (channel values, targets, program starts, blackout, the protection switch), and the
  venue (limits, zones, profiles, the new settings). Every value is checked for range and finite
  numbers at the check; an invalid one makes its fixture dark (FR-004).
- **Dangerous operations** reached by that input (network calls, file paths, shell, eval, queries,
  hardware commands): hardware output. In this item it reaches only the simulator; the guard is the
  check itself and the frame type that only the check creates (FR-001). Switching zone protection
  off is limited to the host (FR-017).
- **Secrets and personal data** touched: none.
- **New dependencies**: `allocation-counter` 0.8.1, a dev-dependency of `crates/safety` for the
  no-allocation test (plan, New dependencies). `proptest` comes with the venue crate (DMX-12); the
  compile-fail test uses a doc test (`cargo test --doc`).
