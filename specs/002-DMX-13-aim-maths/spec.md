# Feature Specification: Aim maths

**Feature Branch**: `feat/DMX-13-aim-maths`

**Created**: 2026-12-07

**Status**: Draft
**Issue**: DMX-13 (record: `docs/items/DMX-13.md`)
**Work type**: feature
**AI level for this work**: ai-assist

**Input**: User description: "DMX-13 aim maths, from docs/items/DMX-13.md (goal, scope, choices and acceptance criteria are the input)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Know where a head points (Priority: P1)

For any pan and tilt of a moving head, or the fixed direction of a light without pan and tilt,
the studio knows the beam: where it starts, which way its centre line runs, and the cone around
it with the margin. The safety check (DMX-14) and the 3D view (DMX-17) read the same answer, so
what the operator sees is what the safety check checks.

**Why this priority**: The safety check cannot judge a frame without it, and the aim of story 2
is tested against it.

**Independent Test**: Place a head on the floor, on the ceiling and on a wall, set known pan and
tilt values, and compare the beam with directions computed by hand.

**Acceptance Scenarios**:

1. **Given** a profile whose calibration says the beam points straight out of the base at the
   reference pan and tilt, and a head of that profile standing on the floor, **When** its beam is
   computed at the reference values, **Then** the centre line points straight up.
2. **Given** the same head hanging from the ceiling (`pitch_deg` 180), **When** its beam is
   computed at the reference values, **Then** the centre line points straight down.
3. **Given** the Beamz profile, whose beam points to the front of the housing (the side of the
   display) at pan 0 with tilt down, and a second profile whose beam points to the left of the
   housing at the same values, **When** both heads stand the same way, **Then** their beams differ
   by 90 degrees around the base.
4. **Given** a profile with a mirrored pan direction, **When** pan increases, **Then** the beam
   turns the other way than with a normal pan direction.
5. **Given** a head with a pan offset of 10 degrees, **When** its beam is computed, **Then** the
   centre line turns 10 degrees further than without the offset.
6. **Given** a head with `invert_pan`, **When** pan moves up, **Then** the centre line turns the
   other way than without the flag.
7. **Given** a PAR without pan and tilt, **When** its beam is computed, **Then** the centre line
   follows its orientation.

---

### User Story 2 - Point a head at a place in the room (Priority: P2)

The operator or a cue names a point in the room; the studio returns the pan and tilt, in degrees
and as DMX values, that put the centre of the beam on that point. When several pan and tilt pairs
reach the point, the one nearest the current pan and tilt wins, so the head takes the shortest
move. A point the head cannot reach gives an error with the reason; the studio never aims at the
nearest reachable point instead.

**Why this priority**: Live control (DMX-15) and the 3D view (DMX-17) aim by point. It builds on
story 1.

**Independent Test**: Aim Moving Head 1 of the v1 venue at hand-picked points and compare with
hand-computed angles; aim at random points and check that the beam of the result passes through
the point.

**Acceptance Scenarios**:

1. **Given** a hanging head and a point on the floor below it, **When** the head is aimed,
   **Then**, with the default calibration, tilt is 0 and the beam of the result passes through the point within 0.1 degree.
2. **Given** a head with 540 degrees of pan and a current pan of +200 degrees, **When** it is
   aimed at a point reachable at −100 and +260 degrees, **Then** +260 is returned.
3. **Given** a point outside the tilt range of the head, **When** the head is aimed, **Then** an
   error names the tilt range as the reason and no pan or tilt is returned.
4. **Given** a head with only coarse pan and tilt channels, **When** it is aimed, **Then** the
   result carries the angle error of the DMX values, up to half a coarse step.

---

### User Story 3 - Test a beam against a zone (Priority: P3)

For a head at a pan and tilt, the studio tells whether its beam, as a cone with the widest beam
angle plus the margin, can reach a zone. When the answer is not certain, it counts as a hit. The
safety check (DMX-14) uses this to keep beams out of dark zones and heads out of keep-out zones.

**Why this priority**: The first safety rule on beams depends on it; it builds on story 1.

**Independent Test**: Place zones (boxes and prisms) around a head, test pan and tilt values
whose cone clearly misses, clearly hits and just touches each zone, and compare with a dense
sample of rays through the cone.

**Acceptance Scenarios**:

1. **Given** a beam whose centre line misses a zone but whose margin reaches it, **When** the
   beam is tested, **Then** it is a hit.
2. **Given** a beam that passes a zone with room to spare, **When** it is tested, **Then** it is
   not a hit.
3. **Given** a case where the test cannot decide, **When** it is tested, **Then** it is a hit.
4. **Given** a zone shaped as a prism (floor outline and height range), **When** a beam enters it
   through a side, **Then** it is a hit.

### Edge Cases

- A point at the position of the head itself: error (no direction).
- A point exactly on the pan axis (straight along the base normal): every pan reaches it; the
  current pan is kept.
- Pan or tilt ranges above 360 degrees: the same direction is reachable at several pan values;
  the nearest wins.
- A tie between two pairs at the same distance from the current pan and tilt: the pan nearest the
  middle of its range wins.
- A beam that starts inside a zone: a hit.
- A zoom profile: the widest angle of the zoom range is used for the zone test.
- Not-a-number, infinite values, and ranges of 0 or less: refused with an error.
- A beam angle over 180 degrees: refused (the venue model allows at most 180). The margin may
  widen the cone of the zone test beyond a half sphere, up to 135 degrees on each side of the
  centre line.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The studio MUST compute the beam of a head for its pan and tilt: its start at the
  head position and the direction of its centre line in room coordinates. The computation applies,
  in this order: the placement of the fixture (position, then orientation as in FR-012), the
  calibration of its profile (FR-013), then the pan and tilt offsets and invert flags of the
  fixture.
- **FR-002**: The studio MUST convert between DMX values and angles: an axis covers its range in
  degrees over its DMX values, linear, measured from the reference value of the profile
  calibration. With a fine channel the value has 16 bits, without one 8 bits.
- **FR-003**: The studio MUST compute, for a point in the room, every pan and tilt pair within the
  ranges of the head whose beam passes through the point, and return the one nearest the current
  pan and tilt; a tie goes to the pan nearest the middle of its range.
- **FR-004**: The studio MUST return an error with the reason when no pair reaches a point
  (outside the tilt range, at the head position), and MUST NOT return a pan or tilt in that case.
- **FR-005**: The beam of the pan and tilt returned by FR-003 MUST pass through the point within
  0.1 degree.
- **FR-006**: The DMX values of an aim MUST be within half a step of the computed angles; without a
  fine channel the result MUST carry that error in degrees.
- **FR-007**: Floor, ceiling and wall mounting MUST give the angles computed by hand.
- **FR-008**: The studio MUST test the beam volume of a head against a zone: a cone from the head
  position with the widest beam angle of its profile plus the margin on each side, against a box
  or a prism. A result that is not certain MUST count as a hit.
- **FR-009**: A light without pan and tilt MUST have a beam along its orientation, for FR-001 and
  FR-008.
- **FR-010**: The studio MUST refuse not-a-number and infinite values, ranges of 0 or less, a beam
  angle over 180 degrees, and a fixture or profile with errors, with an error that names the
  value or the problem.
- **FR-011**: The safety check and the 3D view MUST use these functions; no second implementation
  of aiming or of the beam exists.
- **FR-012**: The orientation of a fixture MUST rotate its housing into the room as yaw about `z`,
  then pitch about `y`, then roll about `x`. The housing has its front on the side the display
  faces, `z` out of the base and `y` to the left of the front. `pitch_deg` 180 hangs a head that
  stands on the floor at 0.
- **FR-013**: A profile with pan or tilt MUST carry a calibration that the operator enters when
  the profile is made: the reference DMX values of pan and tilt (default: the middle values), the
  direction of the beam at that reference relative to the housing (an angle around the base from
  the front, and an angle up from the base plane), and for pan and for tilt whether the axis turns
  the normal way or mirrored. The calibration covers any turn or mirroring, not a fixed list of
  cases. A profile without a calibration gets the default: middle values, beam straight out of the
  base, both axes normal.
- **FR-014**: A fixture MUST take the calibration of its profile when it is placed; its own pan and
  tilt offsets and invert flags then adjust that single head.

### Key Entities

- **Head mounting**: position, orientation (yaw, pitch, roll), pan and tilt offsets and invert
  flags; from the fixture of the venue model (DMX-12).
- **Profile calibration**: reference pan and tilt DMX values, the beam direction at that reference
  relative to the housing front and base, and the direction (normal or mirrored) of each axis;
  part of the profile, stored with the venue.
- **Axis**: pan or tilt, with its range in degrees and whether it has a fine channel; from the
  profile.
- **Beam**: start, centre line direction, cone angle (range with zoom) and margin; from the
  profile, default a 25 degree cone with 5 degrees margin.
- **Zone**: a box or a prism with its rule; from the venue model.
- **Aim**: pan and tilt in degrees, their DMX values, and the angle error of those values.
- **Aim error**: the reason a point cannot be reached or an input is refused.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Over at least 10,000 random positions, mountings and reachable points, the beam of
  the aim passes through the point within 0.1 degree, in every case.
- **SC-002**: The DMX values of an aim stay within half a step of the angles: about 0.004 degrees
  with a fine channel on a 540 degree axis, about 1.06 degrees with the coarse channel alone, in
  every random case.
- **SC-003**: Over at least 10,000 random beams and zones, no beam that a dense sample of rays
  through its cone shows inside a zone is reported as a miss (0 missed hits).
- **SC-004**: Floor, ceiling and wall heads, and Moving Head 1 of the v1 venue, give the angles
  computed by hand within 0.1 degree.
- **SC-005**: Aiming and the zone test for 50 heads and 50 zones together take under 1 ms on the
  venue laptop, so the safety check fits in one update at 44 Hz.

## Assumptions

- Units and axes come from the venue model: metres and degrees, `z` up, origin at the room centre
  on the floor.
- "Nearest to the current pan and tilt" is measured as the larger of the pan and the tilt change,
  since both axes move at the same time; the sum of both breaks a tie before the middle-of-range
  rule applies.
- The cone of the zone test has no end: it reaches as far as the zone. The room walls do not
  stop it, so a zone behind a wall still counts.
- The current pan and tilt is a required input of the aim; at start-up the caller passes the pan
  and tilt of the middle DMX values.
- Calibration of mounting from marks, movement over time and the route around zones (DMX-18) are
  out of scope.
- The venue types (DMX-12) are on `dev`; the profile of the venue model gains the calibration
  fields (FR-013). A profile saved without them loads with the default calibration, so the venue
  format version stays 1.
- The calibration is entered as numbers in this feature; a fixture editor that helps find them
  comes later (DMX-20 or the UI items).

## Proof *(mandatory, dev-standard preset)*

| ID | How it is proven | Kind (test / manual / review) |
|----|------------------|-------------------------------|
| FR-001 | unit tests: beam of floor, ceiling and wall heads at known pan and tilt against hand-computed directions | test |
| FR-002 | unit tests: reference value is the calibrated direction, ends of the range, 8 and 16 bit | test |
| FR-003 | unit tests with pan ± 360 degrees and the flip: nearest pair returned, tie rule | test |
| FR-004 | unit tests: point outside the tilt range and at the head position give the reason and no aim | test |
| FR-005 | property test: aim then beam passes through the point within 0.1 degree | test |
| FR-006 | property test: DMX values within half a step; coarse-only error reported | test |
| FR-007 | unit tests: floor, ceiling and wall heads against hand-computed angles | test |
| FR-008 | property tests tagged `safety`: cone with margin against box and prism; uncertain counts as a hit | test |
| FR-009 | unit test: PAR beam follows its orientation, also in the zone test | test |
| FR-010 | unit tests: not-a-number, infinite, zero range, a beam angle over 180 degrees and a profile with errors refused; property test with arbitrary numbers: an error, never a panic | test |
| FR-011 | review: the safety check (DMX-14) and the 3D view (DMX-17) call `crates/aim`; no other aiming code | review |
| FR-012 | unit tests: yaw, pitch and roll each alone and combined against hand-computed directions; `pitch_deg` 180 hangs the head | test |
| FR-013 | unit tests: the Beamz calibration (front at pan 0, tilt down) and a head pointing left differ by 90 degrees; mirrored pan and tilt; 180 degree offset; default calibration; venue round trip with and without the fields | test |
| FR-014 | unit test: a placed fixture takes the profile calibration, its own offsets and invert flags add to it | test |
| SC-001 | property test, 10,000 cases | test |
| SC-002 | property test, 10,000 cases, with and without a fine channel | test |
| SC-003 | property test tagged `safety`, 10,000 cases against a dense ray sample | test |
| SC-004 | unit tests with hand-computed angles, including Moving Head 1 of the v1 venue | test |
| SC-005 | timing test in release mode on the venue laptop, times printed | manual |

## Security & Data *(mandatory, dev-standard preset)*

- **User input** entering the system in this feature: numbers from the venue (positions,
  orientations, ranges, beams, zones) and points from the engine, the UI and the API. Every input
  is checked for finite values and valid ranges before use (FR-010).
- **Dangerous operations** reached by that input (network calls, file paths, shell, eval, queries,
  hardware commands): none directly. The results feed the safety check, where a missed hit would
  let a beam into a zone; the zone test therefore counts every uncertain case as a hit (FR-008),
  with `safety` property tests.
- **Secrets and personal data** touched: none.
- **New dependencies**: none planned; the maths uses plain floating point. `proptest` for tests
  comes with the venue crate (DMX-12).
