# DMX-14: Safety check and simulated output

## Goal

No value reaches an output without passing one safety check, and that holds from the first line of
output code. A simulated output makes the app usable without an interface.

## Scope

- In: `crates/safety` (limits, no-go zones), the output trait and simulator in `crates/output`, blackout.
  `ARCH_CMD` narrowed to the crates of ADR 0003 that exist: only `crates/output` depends on
  `serial2` and on `crates/safety`, and no crate depends on `crates/output` yet. Allowing
  `apps/output` and `apps/supervisor` to link it is a `TODO.md` item, before either app exists.
- Out: the route around a keep-out zone (DMX-18; until it exists the head stops before the zone), DMX4ALL driver, latency timer (DMX-10), supervisor and port ownership (DMX-11).

## Research

- [Output, engine and safety](../research/stack-output-engine-safety.md): C-2, C-3.
- QA-2, ASR-3 and ASR-4 in [quality attributes](../product/quality-attributes.md).

## Choices

| Date | Choice | Reason | Decided by |
|---|---|---|---|
| 2026-12-01 | A zone has a rule: dark, keep out, or both | the right reaction depends on the zone | owner |
| 2026-12-01 | The profile defines the beam; the default is a cone plus a margin | lights have different beam types | owner |
| 2026-12-01 | Dark: the head moves through the zone with the light off | zone rule | owner |
| 2026-12-01 | Keep out: the head moves around the zone along the closest edge, or similar | zone rule | owner |
| 2026-12-01 | The path between two positions is checked, by the rule of each zone it crosses | a sweep can cross a zone | owner |
| 2026-12-01 | Movement in small steps is an option, off by default | steps can slow or roughen movement on a slow interface | owner |
| 2026-12-01 | Default beam: 25 degree full cone, 5 degree margin on each side | start value, set per fixture | owner |
| 2026-12-01 | Built-in programs run freely without zones; with zones they need zone protection switched off for the venue | a program on the light is outside the control of the app | owner |
| 2026-12-01 | No dimmer or shutter, or none configured: keep out, forced in the fixture setting | the light cannot go dark | owner |
| 2026-12-01 | No way out: dark, then move to the edge or reset where possible | no safe lit position | owner |
| 2026-12-08 | "Both": keep out, and dark whenever the beam can be inside | the strictest of the two rules | owner |
| 2026-12-08 | A target inside a keep-out zone: the head stops at the closest allowed edge and the operator sees the zone and the reason | the operator gets the nearest safe result | owner |
| 2026-12-08 | A move without steps whose possible path touches a dark zone is dark for the whole move, from the start until the head has surely arrived | pan and tilt run at different, unknown speeds | owner |
| 2026-12-08 | Unknown position (start-up, reset): dark until the head has surely reached the commanded position, from the profile speed | a lit beam at an unknown position can reach a zone | owner |
| 2026-12-08 | A profile without a head speed uses a fixed default wait, set per fixture | heads differ; measured values replace the default | owner |
| 2026-12-08 | Two blackout stages: normal sets dimmer, shutter and program channels to their off value; hard sets every channel to 0 and sends the device blackout command | a built-in program may ignore the dimmer | owner |
| 2026-12-08 | Hard blackout from the output process sends the dark value on dimmer and shutter channels whose dark value is not 0; the supervisor sends 0 everywhere | the output process knows the profiles, the supervisor does not | owner |
| 2026-12-08 | A normal blackout from a stopped source lifts when requests return; hard blackout and other faults wait for the operator | a short stop does not need a person; a hard stop does | owner |
| 2026-12-08 | A target behind a keep-out zone stops at the edge on the direct path until DMX-18 | the closest edge overall needs a route | owner |
| 2026-12-08 | The stage used on a fault is a venue setting; hard is the default | the safest default, relaxed on purpose | owner |
| 2026-12-08 | The supervisor always sends hard blackout | it holds no venue profiles to find dimmer or program channels | owner |
| 2026-12-08 | Channel limits: minimum and maximum per channel in the profile; a fixture narrows them, never widens | shared defaults per fixture type, a tighter limit for one head | owner |
| 2026-12-08 | Check time for 50 heads and 50 zones: under 5 ms, target 2 to 3 ms | room for the engine within one 44 Hz update | owner |
| 2026-12-08 | The two DMX-12 profile bugs (unknown v1 `fixture_type`, contradictory profile values) stay separate items, after DMX-14 | small change (constitution VI) | owner |
| 2026-12-09 | Zone protection exists for the venue and per fixture, on by default; off for the venue ignores every zone for every fixture, off for a fixture ignores every zone for that fixture, keep out of a fixture without a dimmer or shutter included; channel limits and blackout stay; every deviation gives a warning | the choice belongs to the operator; the studio sets the safest default and warns | owner |
| 2026-12-09 | The possible region of a head shrinks over time at the travel-time speeds; a light that went dark comes back only when the head has settled | a head in an effect never settles, so its region grew over the whole effect and the check took too long | owner |
| 2026-12-09 | The keep-out search takes 8 steps: the stop point lies at most 1/256 of the move short of the edge | a head parked at an edge searches again in every update | owner |
| 2026-12-09 | The no-allocation test uses the dev-dependency `allocation-counter` | the workspace forbids `unsafe`, which a counting allocator needs | owner |
| 2026-12-09 | A fixture inside or within 5 cm of a keep-out zone stays dark, and the venue warns | no position keeps its beam out of the zone | owner |
| 2026-12-09 | The safety property tests take 256 cases in a coverage build and 10,000 in every other run | coverage only records which lines run; the test and safety stages keep the full count | owner |
| 2026-12-09 | The check time of SC-005 is decided after `check_timing` on the venue laptop | 7.6 ms on the development PC with the stress scene | owner |
| 2026-12-10 | Channel limits win over keep-out moves: the escape search stays within the limits, held pan and tilt come back within them, and a head with no free position within its limits stays dark with "no way out" | a limit can keep a head off a truss or wall; the review found pan and tilt sent past it | owner |
| 2026-12-10 | Hard blackout keeps 0 on pan and tilt, also where that points a beam into a keep-out zone; a normal blackout keeps pan and tilt | hard blackout is the last resort and does not depend on positions | owner |
| 2026-12-10 | Hard blackout from the output process sends 0 on every channel, the same as the supervisor; dark values other than 0 (a reverse dimmer) belong to the normal blackout. Replaces the choice of 2026-12-08 | one meaning of hard blackout everywhere | owner |
| 2026-12-10 | A limit on a program channel that excludes its off value is a venue error; the fixture has no output | the check never chooses between the limit and the off value at run time | owner |
| 2026-12-10 | Before a move that needs the light dark, pan and tilt wait one update for a late dark frame plus the dimmer response time (one update without one) | the zone property with late frames found a lit beam in a dark zone when the dark frame came late and the move frame on time | owner |
| 2026-12-10 | SC-005 stays open with the times on record (6.0 ms on the venue laptop); optimisation of the check waits for a test on real lights | the stress scene of 50 heads and 50 zones exceeds one universe and the first setup; real hardware shows which load matters | owner |
| 2026-12-17 | A venue change during a normal blackout: a slot keeps its held value only where the same fixture, with the same profile and address and output in both venues, owns it, within the new limits; every other slot is 0 | a held value that lands on another fixture's dimmer lights it during blackout (quality review F1) | owner |
| 2026-12-18 | "The same profile" across a venue change means the same content, not the same identifier | a profile edited under its identifier can give a held value a new meaning, such as pan (second review N2) | owner |
| 2026-12-18 | Limits guard what a program sends and never block a blackout or a dark light: a dark value goes out outside its limit, hard blackout sends 0 everywhere, a value the check cannot keep within its limits makes the light dark; a normal blackout keeps held values within the limits | 0 on every channel is safe for the hardware; a blackout always comes first (first review F3) | owner |
| 2026-12-18 | A fixture the venue switches off gets its dark values and 0 elsewhere, because every such reason is an error or a laser; a fixture a person switches off on purpose, once it exists, gets a normal blackout of that fixture | an error falls back to 0 (first review F3) | owner |
| 2026-12-18 | Fixture defaults (the values a fixture returns to outside a cue, dark or lit) are a new item; where a blackout returns to defaults is decided when they exist | a new concept, outside this item | owner |
| 2026-12-18 | A changed value without a recorded reason keeps the fallback reason "outside range" in the report | first review F8 | owner |
| 2026-12-18 | The `compile_fail` examples stay; rustdoc checks their error codes only on nightly. Looked at again when it matters | first review F4; `ARCH_CMD` guards the crate graph | owner |
| 2026-12-18 | `set_zone_protection` allocates nothing, like `release` | a switch happens during a show (second review N3) | owner |
| 2026-12-20 | Zone protection switched on during a latched normal blackout keeps the held frame until the release, and a fixture without a dimmer or shutter keeps 0 as its safe state within this item: a known gap. What a blackout or a safety rule does to a moving head without a dimmer (0 on pan and tilt can aim it somewhere worse) and a virtual intensity that drops the colour channels are a new item, decided after a test on real lights | 0 on pan and tilt is not always the safe aim for a lit head; real hardware shows which reaction holds (fourth review, finding 3) | owner |
| 2026-12-20 | Every safety rule of this item gets a test on real lights, as its own item | the simulator proves logic only | owner |
| 2026-12-20 | `.run/build-debug.run.xml` stays in this PR | RustRover adds the dev build profile when the run configuration is saved | owner |
| 2026-12-19 | A venue change during a normal blackout also compares the mounting and the zone rules that act on a fixture: the shape and rule of each zone in venue order, none while zone protection is off; any change, zone protection switched on or off included, gives 0 on its slots. A zone's id and name are left out | a fixture without a dimmer or shutter stays lit in a normal blackout, and its held pan and tilt could aim the beam into a new or moved zone (third review, finding 2) | owner |

## Spec

[`specs/003-DMX-14-safety-and-simulator/spec.md`](../../specs/003-DMX-14-safety-and-simulator/spec.md):
five stories, FR-001 to FR-026, SC-001 to SC-006, written from the criteria below.

## Open questions

- None open. The safety rules were answered on 2026-12-08 (Choices).

## Next

- None: merged in PR 14. Open work continues in its own items: DMX-31 (SC-005 check time),
  DMX-32 (fixture defaults), DMX-33 (`compile_fail` examples), DMX-34 (`ARCH_CMD`), DMX-35
  (`scripts/check proof`), DMX-36 (fixture without a dimmer or shutter), DMX-37 (the rules on
  real lights) and DMX-38 (sast and canary locally).

## Log

- 2026-12-01: drafted; numbered on the owner's request; the criteria wait for owner review.
- 2026-12-08: owner answered the safety questions; blackout split into two stages.
- 2026-12-08: spec written; channel limits and the check time decided by the owner.
- 2026-12-08: plan, research, data model, contract and quickstart written; owner answered the three
  plan questions, FR-021 and FR-023 changed to match.
- 2026-12-08: tasks written (T001 to T040).
- 2026-12-09: analysis: 12 findings fixed in spec, plan, research, data model, contract and tasks;
  owner chose zone protection per venue and per fixture.
- 2026-12-09: T001 to T038 built except T034; the zone property tests found three faults in the
  check, fixed before the tests passed (How it was verified).
- 2026-12-09: profiling of the check time; owner chose a region that shrinks over time (R-3) and
  a keep-out search of 8 steps (R-6); the remaining gap to 5 ms is recorded, the decision waits
  for the venue laptop.
- 2026-12-09: T034 built with `allocation-counter`; review findings answered by the owner: venue
  warnings for a fixture inside a keep-out zone and for a fixture on an undriven universe; 256
  property cases in the coverage build; `check` and `Tables::new` split under the complexity
  limit; yanked `serde` 1.0.229 on `dev` added to `TODO.md` as its own item.
- 2026-12-10: T040 on the venue laptop: quickstart on Fedora passes, `check_timing` 6.1 ms per
  frame on battery and 6.0 ms on mains power with the performance profile; owner keeps SC-005
  open and moves the optimisation after a test on real lights. Owner review of the safety code
  done; the yanked `serde` item numbered DMX-26.
- 2026-12-10: `/quality-review`: needs changes. Pan and tilt from the head step went out past
  the channel limits (escape search, dark hold at start-up, held values after a venue change or
  hard blackout); fixed in the head step with three tests that fail before the fix. Quickstart on
  Windows 11 passes except the timing row.
- 2026-12-10: owner: hard blackout keeps 0 on pan and tilt against keep-out zones, and the
  output process sends 0 on every channel like the supervisor. Tests changed with it (label
  `test-change`): `safety_hard_blackout_is_zero_on_every_channel` (was `..._except_non_zero_dark_values`),
  the hard stage of `safety_no_lit_value_during_blackout`, and the profile warning text in
  `safety_fields.rs`.
- 2026-12-10: zone property tests made stricter (label `test-change`): the head starts at a
  position the check does not know and every frame is judged from start-up, frames reach the
  head up to one update late, and the head is looked at every degree it turns. Two faults planted
  in the check (light at an unknown position; frames taken as never late) fail the new tests;
  the old tests missed the second, and their keep-out test missed the first.
- 2026-12-10: the stricter dark-zone property found a fault: a dark frame 11 ms late and the move
  frame on time lit the beam in a dark zone for about 2 ms. Owner chose a wait of one update more
  before the move (`dark_ready` in `head.rs`); the found case is the fixed test
  `safety_late_dark_frame_keeps_beam_out_of_dark_zone`, which fails before the fix. Three fixed
  tests expect the move one update later (label `test-change`).
- 2026-12-10: the changes after `d051d84` were lost from the working tree in a pull and restored
  from the RustRover shelf of 19:45; `scripts/check all` ran again on the restored tree.
- 2026-12-17: `dev` with DMX-26 merged into the branch. Owner review of the safety code after
  `d051d84` done; owner review of QA-2 and ASR-3 done: both state what holds with zone protection
  off. `scripts/setup` in the worktree; `scripts/check all` and coverage pass on the venue laptop.
- 2026-12-17: `/quality-review`: needs changes, 11 findings. F1: `update_venue` during a normal
  blackout kept the frame of the old venue, so a re-patch lit a fixture and left values on slots
  without a fixture. F2: switching zone protection on started the head from the pan and tilt held
  before protection went off, so it moved while the light was still on. Four tests tagged
  `safety`; three fail before the fixes. Owner chose 0 for every slot an unchanged fixture does
  not own (Choices). F3 to F11 open (Next).
- 2026-12-18: owner review of the fixes of F1 and F2, line by line; `scripts/check all` passes
  at `fb4cc5f`.
- 2026-12-18: second `/quality-review`: needs changes. F1 and F2 fixed; N1: of the FR-020 rule
  only the address change had a test, and removing the output check, the profile check or the
  clamp left every test passing (mutation run); N2: "same profile" compared identifiers; N3:
  `set_zone_protection` allocated; N4: the protection test covered the venue switch only; N5:
  record out of date. Owner answered N2, F3, F4, F8 and N3 (Choices). Profile compared by
  content; five tests tagged `safety` and the no-allocation test extended; each mutation above
  fails its own test. The check "output in the old venue" has no test that can fail: a fixture
  without output sends only 0 and its dark values, the same in both cases; it matters once a
  fixture can be switched off on purpose. F6, F7, F9 and F11 fixed, F5 a known gap.
- 2026-12-19: owner review of the safety code of `1875474`, line by line; `bd6a521` committed
  and pushed with the answers to the third review.
- 2026-12-19: third `/quality-review`: needs a person's decision. Every earlier finding fixed,
  accepted or a known gap, except F10 (owner). Finding 2: the FR-020 rule did not compare the
  mounting or the zones, so a fixture without a dimmer or shutter, lit in a normal blackout,
  kept its held pan and tilt after a move or a new keep-out zone. Owner chose to compare both
  (Choices). Seven tests tagged `safety`; six fail before the fix, the seventh proves the same
  zones keep the held values. The allocation test asserts each protection switch; the FR-003
  proof row, the test count and the order of the Choices are brought up to date.
- 2026-12-20: fourth `/quality-review` at `bd6a521`: needs a person's decision. The protection
  terms of the FR-020 comparison had a test for the venue's protection only: dropping the
  fixture's own protection in either venue, or comparing the stored protection in place of the
  one switched at the host, left every test passing (mutation run). Three tests tagged `safety`
  close it. Zone protection switched on during a latched normal blackout keeps a fixture without
  a dimmer or shutter lit at its held aim; owner chose a known gap and a new item, with what a
  blackout does to such a head (Choices). The `.run` file and the `draft-standard-gaps.md` row of
  `6bb2353` are the owner's.
- 2026-12-20: owner review of the safety code of `bd6a521` (`renew_normal_blackout` and
  `zone_rules` in `check.rs`), line by line; DMX-26 set to `done` in `TODO.md`.
- 2026-12-20: merged into `dev` (PR 14, `956d3cb`); `scripts/check all` passes on `dev`. The
  follow-up items numbered DMX-31 to DMX-38; DMX-14 set to `done` in `TODO.md`.

## Issue

Closes: DMX-14

## What and why

The safety check in `crates/safety` judges every frame before it reaches an output: channel
limits, dark and keep-out zones with the possible path of each head, built-in programs, zone
protection per venue and per fixture, and two blackout stages. Only the check can make the frame
type an output accepts, and `ARCH_CMD` keeps the crate graph of ADR 0003. `crates/output` adds the
output loop and a simulator that records frames and can be slow, fail or disconnect, so the
studio runs without an interface. Constitution VII: the limits and zones live in one place on the
output side, and a fault ends in blackout.

## Acceptance criteria

- [x] Only the safety check can create the frame type that an output accepts (ASR-3) — verified by: compile-fail test, `ARCH_CMD` (the two `compile_fail` examples in `crates/output/src/lib.rs` (E0451, E0599), `ARCH_CMD` in the architecture stage)
- [x] Limits hold for every channel value — verified by: property test tagged `safety` (`safety_values_stay_within_profile_and_fixture_limits` (10,000 cases), `safety_keep_out_never_moves_a_head_past_its_limits`, `safety_release_from_hard_blackout_keeps_the_limits`, `safety_venue_change_keeps_the_new_limits`); a dark value outside its limit still goes out, because a blackout and a dark light come before a limit (`safety_dark_value_outside_its_limit_goes_out`)
- [x] Dark zone: every frame in which the beam can be inside has the light off; it returns only when the beam is surely out — verified by: property test tagged `safety` (`safety_no_lit_beam_in_dark_zone` (10,000 cases), `safety_move_across_dark_zone_is_dark_for_whole_move`, `safety_late_dark_frame_keeps_beam_out_of_dark_zone`)
- [x] Keep-out zone: no frame sends a position that brings the beam inside, on or off — verified by: property test tagged `safety` (`safety_no_position_in_keep_out_zone` (10,000 cases), `safety_head_inside_keep_out_zone_stays_dark`)
- [x] Both rules on one zone, and overlapping zones with different rules, give the strictest result — verified by: property test tagged `safety` (`safety_both_rule_keeps_out_and_darkens`, `safety_overlapping_zones_apply_every_rule`, and both properties draw every rule)
- [x] The path between two positions is checked, with pan and tilt at different speeds — verified by: property test tagged `safety` on simulated heads with lag (both zone properties: heads 1 to 3 times faster than stated, pan and tilt speeds drawn apart)
- [x] The light is dark before the beam can reach a dark zone, for a fixture with a slow dimmer as well — verified by: test tagged `safety` on a simulated head (`safety_slow_dimmer_is_off_before_beam_arrives`, `safety_dark_value_goes_out_before_first_pan_or_tilt_change`)
- [x] The safety check does not trust the route planner: a wrong route is stopped or dark — verified by: test tagged `safety` with a planted wrong route (`safety_wrong_route_is_stopped_or_dark`)
- [x] A built-in program starts when the venue has no zones, or zone protection is off for the venue or the fixture; otherwise it is refused with the reason — verified by: test tagged `safety` with the fixtures in use (`safety_program_runs_without_zones`, `safety_program_runs_with_protection_off`, `safety_program_runs_on_fixture_with_protection_off`, `safety_program_refused_with_zones_and_protection_on`)
- [x] Zone protection is on by default for the venue and each fixture, only a person on the host switches it off, no zone rule acts where it is off, channel limits and blackout stay active, and each one switched off gives a warning — verified by: test tagged `safety` (`safety_protection_on_by_default`, `safety_remote_cannot_switch_protection_off`, `safety_remote_cannot_switch_fixture_protection_off`, `safety_fixture_protection_off_ignores_zones_for_that_fixture_only`, `safety_limits_and_blackout_stay_active_with_protection_off`, `safety_protection_off_warns_for_venue_and_fixture`)
- [x] Switching protection on, or adding a zone, stops running programs and keeps those lights dark until their position is certain — verified by: test tagged `safety` (`safety_protection_on_stops_programs_and_darkens_until_certain`, `safety_fixture_protection_on_stops_its_program`, `safety_added_zone_stops_programs_and_darkens_until_certain`, `safety_protection_on_does_not_move_lit_head_to_old_position`, `safety_fixture_protection_on_does_not_move_lit_head_to_old_position`)
- [x] QA-2 and ASR-3 say what holds with zone protection off — verified by: owner review of the quality attributes (2026-12-17)
- [x] A fixture without a dimmer or shutter treats every zone as keep out; no setting turns that into dark, and only zone protection off for the venue or the fixture lifts it — verified by: test tagged `safety` (`safety_no_dimmer_or_shutter_turns_dark_zone_into_keep_out`, `safety_venue_protection_off_lifts_keep_out_of_fixture_without_dimmer`)
- [x] No way out: the light goes dark first, and moves only after that — verified by: test tagged `safety` (`safety_no_way_out_goes_dark_before_moving`)
- [x] The operator sees which zone acts on which light and why — verified by: unit test on the reported reason (`every_reason_names_fixture_zone_and_limit`, `report_of_a_frame_describes_each_entry`)
- [x] An unknown position, an invalid number or a missing profile counts as unsafe, and a slot without a fixture stays 0 — verified by: tests tagged `safety` (`safety_start_up_is_dark_until_travel_time`, `safety_mounting_value_not_finite_is_dark`, `safety_missing_profile_is_dark`, `safety_slot_without_fixture_stays_zero`)
- [x] A failed output or a stopped source leads to blackout within 1 s on the simulator (ASR-4) — verified by: test tagged `safety` (`safety_new_venue_output_failure_reaches_hard_blackout_within_1s`, `safety_stopped_source_reaches_venue_stage_within_1s`, `safety_disconnect_reaches_blackout_after_reconnect_first`)
- [x] Normal blackout sets dimmer, shutter and program channels to their off value; hard blackout sets every channel to 0 and sends the device blackout command — verified by: tests tagged `safety` on the simulator (`safety_normal_blackout_sets_dark_and_program_off_values`, `safety_hard_blackout_is_zero_on_every_channel`, `safety_hard_blackout_sends_device_command_after_frame`, `safety_no_lit_value_during_blackout`)
- [x] A venue change during a normal blackout lights nothing: an unchanged fixture keeps its held values, every other slot is 0 — verified by: tests tagged `safety` (`safety_venue_change_during_normal_blackout_keeps_new_dimmer_dark`, `safety_venue_change_during_normal_blackout_zeroes_slots_without_fixture`, `safety_venue_change_during_normal_blackout_keeps_unchanged_fixture_held`, `safety_venue_change_during_normal_blackout_zeroes_fixture_without_output`, `safety_venue_change_during_normal_blackout_zeroes_fixture_with_changed_profile`, `safety_venue_change_during_normal_blackout_keeps_held_values_within_new_limits`, `safety_venue_change_during_normal_blackout_zeroes_moved_fixture`, `safety_venue_change_during_normal_blackout_zeroes_fixture_with_new_zone`, `safety_venue_change_during_normal_blackout_zeroes_fixture_with_moved_zone`, `safety_venue_change_during_normal_blackout_zeroes_fixture_with_changed_zone_rule`, `safety_venue_change_during_normal_blackout_zeroes_fixture_when_protection_comes_on`, `safety_venue_change_during_normal_blackout_zeroes_fixture_when_protection_goes_off`, `safety_venue_change_during_normal_blackout_keeps_fixture_with_same_zones`, `safety_venue_change_during_normal_blackout_zeroes_fixture_when_its_protection_comes_on`, `safety_venue_change_during_normal_blackout_zeroes_fixture_when_its_protection_goes_off`, `safety_venue_change_during_normal_blackout_compares_protection_switched_at_the_host`)
- [x] A fault uses the venue's blackout stage, hard by default — verified by: test tagged `safety` (`safety_new_venue_uses_hard_blackout_on_a_fault`, `safety_new_venue_output_failure_reaches_hard_blackout_within_1s`)
- [x] A target inside a keep-out zone stops at the closest allowed edge, with the reason — verified by: test tagged `safety` (`safety_target_in_keep_out_stops_at_edge_on_direct_path`, `safety_target_behind_keep_out_stops_at_edge`)
- [x] A head with an unknown position stays dark until it has surely arrived; without a profile speed the fixture's default wait applies — verified by: test tagged `safety` (`safety_start_up_is_dark_until_travel_time`, `safety_without_motion_uses_fixture_default_wait`, `safety_reset_value_makes_position_unknown`, and the start-up assertion of both zone properties)
- [x] The simulator shows sent frames and can be slow, fail and disconnect — verified by: unit tests (`frames_and_device_commands_come_back_in_order_with_their_times`, `slow_mode_stamps_records_later`, `fail_and_disconnected_return_errors_and_record_nothing`)
- [x] The owner reviews the safety code line by line — verified by: owner review, confirmed on
  2026-12-10 for the code of `d051d84` (Log, 2026-12-10), on 2026-12-17 for the changes after it,
  on 2026-12-18 for the fixes of F1 and F2, on 2026-12-19 for the code of `1875474`, and on
  2026-12-20 for the code of `bd6a521`

## How it was verified

- [x] `scripts/check all` passes locally (venue laptop, Fedora, 2026-12-17, after the merge of
  `dev` with DMX-26, and 2026-12-18 at `fb4cc5f`); sast and canary skip, because the opengrep rule
  sets are not vendored
- Answers to the second review (2026-12-18, scratch copy of the branch): `cargo test --workspace`
  300 passed, 0 failed; `cargo clippy --workspace --all-targets -D warnings` clean; mutation run on
  `check.rs`: dropping the output check of the new venue, the profile check, comparing profile
  identifiers only, or the clamp each fails one named test; `forget` in place of `restart` fails
  both protection tests; a list in `set_zone_protection` fails the no-allocation test
- Answers to the third review (2026-12-19, scratch copy of the branch at `1875474`):
  `cargo test --workspace` 307 passed, 0 failed; clippy clean; mutation run on `check.rs`:
  dropping the mounting check, the zone-rule check, the zone shape or the zone rule, or ignoring
  the venue's zone protection in the old or the new venue, each fails a named test
- Answers to the fourth review (2026-12-20, scratch copy of the branch at `bd6a521`):
  `cargo test --workspace` 310 passed, 0 failed; clippy clean; mutation run on `check.rs`:
  dropping the fixture's own protection in the old or the new venue, dropping the venue's
  protection in either, or comparing the stored protection in place of the one in force, each
  fails a named test
- Architecture: the `ARCH_CMD` of research R-13 in `project.config` passes; a probe crate that
  depends on `output`, and one that depends on `safety` alone, each make it fail
- Quickstart on Windows 11 (T040, development PC): every row passes except the timing row
  (SC-005)
- Tests: 310 in the workspace, 153 of them tagged `safety` (2026-12-20); the two zone properties and the limit property run 10,000 cases each in the test and safety
  stages
- Coverage: 96.0% of all lines, changed lines over the 80% minimum; the coverage build runs the
  property tests with 256 cases (owner, 2026-12-09). On the venue laptop (2026-12-17) with
  Fedora's LLVM 22 (`LLVM_COV=/usr/bin/llvm-cov`, `LLVM_PROFDATA=/usr/bin/llvm-profdata`):
  95.9% of all lines, `scripts/check coverage dev` passes
- Zone properties (SC-001): a random start position unknown to the check, judged from the first
  frame; each frame 0 to 23 ms late; a look at most every degree of head travel. A light at an
  unknown position and a check that takes frames as never late each make them fail; they found
  the late dark frame fault (Log, 2026-12-10)
- [ ] Manual check: none on real lights; the simulator proves logic only
- Check time, `check_timing` in release on the development PC (50 moving heads, 50 zones, a third
  of them keep-out, every head aimed at a new position in every update):

  | Phase | Mean per frame | Worst frame |
  |---|---|---|
  | Start-up (first 200 frames) | 5.5 ms | 116 ms (the first frame) |
  | Show | 7.6 ms | 14.9 ms |

  Before the two owner choices of 2026-12-09 the show took 10.8 ms (worst 28 ms). Profiling
  showed 98% of the time in the keep-out search: the region of a head that gets a new target in
  every update grew over the whole effect, and a head parked at a keep-out edge searched again in
  every update. SC-005 is not met on this PC.
- Check time on the venue laptop (T040, 2026-12-10): AMD Ryzen AI 7 350, Fedora 44, rustc 1.100.0,
  on battery with the balanced power profile; three runs of the same scene:

  | Run | Start-up mean | Start-up worst | Show mean | Show worst |
  |---|---|---|---|---|
  | 1 (cold, right after the build) | 7.4 ms | 148 ms | 7.1 ms | 22.4 ms |
  | 2 | 4.8 ms | 107 ms | 6.1 ms | 12.2 ms |
  | 3 | 4.8 ms | 109 ms | 6.1 ms | 13.6 ms |

  On mains power with the performance profile (platform profile, CPU governor and energy
  preference `performance`), three runs:

  | Run | Start-up mean | Start-up worst | Show mean | Show worst |
  |---|---|---|---|---|
  | 1 | 4.8 ms | 101 ms | 6.1 ms | 12.1 ms |
  | 2 | 4.8 ms | 102 ms | 6.0 ms | 12.1 ms |
  | 3 | 4.8 ms | 106 ms | 6.0 ms | 12.1 ms |

  SC-005 is not met on the venue laptop: the show takes 6.0 ms per frame against the 5 ms limit,
  on battery and on mains power alike. The power profile changes the worst show frame (12.1 ms
  against 12.2 to 22.4 ms), not the mean. The worst start-up frame (101 to 148 ms) is the first
  frame and exceeds one 44 Hz update (22.7 ms) in every run.
- Quickstart on Fedora (venue laptop, 2026-12-10): `cargo test -p safety -p output`,
  `cargo test -p venue`, the format tests and `scripts/check all` stages test (285 tests), safety
  (128 tests), architecture, complexity, fuzz, build, lockfiles, stack-layer and docs links pass.
  The stages coverage, security-native, quality-canary, hooks and docs lint fail on the laptop's
  environment, not on the code: `llvm-tools-preview` is not installed, and the agent sandbox
  blocks the network, `~/.cargo`, `~/.npm`, `~/.ssh` and writes in `tests/quality-canary`.
  Outside the sandbox, `scripts/check all` passes every stage except two: security-native fails on
  the yanked `serde` 1.0.229, and coverage fails because the Fedora Rust package (rustc 1.100.0,
  LLVM 22) has no `rustup` for `llvm-tools-preview`. Hooks (248 cases), quality-canary (6 cases),
  docs lint, the trivy scans (dependencies, licences, config) and the full-history secrets scan
  pass; sast, canary and Vale are skipped (rule sets not vendored, Vale not installed). On
  2026-12-17 `scripts/setup` installed the tools in the worktree and `scripts/check all` passes,
  coverage and security-native included.
- Not verified / known gaps:
  - SC-005: the check time stays over 5 ms in the stress scene on both machines; open by owner
    decision (Choices, 2026-12-10).
  - The venue laptop runs (times, Fedora quickstart) used the code of `d051d84`, before the
    review fixes of 2026-12-10; the fixes add a limit step per head and one update of dark wait
    before a move into a dark zone, and the times were not measured again.
  - The zone properties judge beams with `aim::beam_hits_zone`, the function the check uses; a
    missed hit in it shows only in DMX-13's ray-sample test `safety_no_missed_hit_against_ray_sample`.
  - The zone properties run one head without channel limits, blackout, release or venue change;
    the fixed tests in `limits_safety.rs`, `blackout_safety.rs` and `keep_out_safety.rs` cover
    those one at a time.
  - While the position is unknown at start-up the head may sweep a keep-out zone dark on its way
    to the first position; the check cannot know that path (FR-012).
  - SC-003 for a failed output: the test chooses a failure of 253 ms and proves the latch and the
    hard blackout frame after recovery. A failed output cannot send blackout itself; within 1 s
    on real hardware rests on the supervisor (DMX-11, ADR 0003).
  - The two `compile_fail` examples in `crates/output/src/lib.rs`: rustdoc checks the error codes
    (E0451, E0599) only on nightly, so on stable any compile error passes; E0599 proves only that
    `from_slots` does not exist (owner, 2026-12-18: accepted, looked at again when it matters).
  - The FR-020 condition "output in the old venue" has no test that can fail (Log, 2026-12-18).
  - Zone protection switched on during a latched normal blackout changes only the head state:
    the held frame stays until the release, so a fixture without a dimmer or shutter stays lit
    at its held aim. A venue change with the same effect gives 0 (owner, 2026-12-20: a new item).
  - The venue-change tests use a PAR with a dimmer; no test shows a lit fixture without a dimmer
    or shutter across a venue change. Its safe state is part of the new item.
  - No safety rule has been tried on real lights; that test is its own item.

## PRs labelled `agent`

Not applicable: no agent label.

## Risk

- Touches guardrail files (.guardrails)? yes: `ARCH_CMD` in `project.config`, an owner change
- Database or API contract change? no
- Rollback: revert
