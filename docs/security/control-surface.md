# Control surface security — DMX Studio

Requirements for every interface that can change state (REST, WebSocket, LAN discovery, desktop
bridge). From constitution principle "Secure control surface". Each requirement gets a test; specs
that touch the control surface link the IDs here in their **Security & Data** section.

| ID | Requirement | Test |
|---|---|---|
| CS-1 | Every state-changing endpoint and every WebSocket requires an authenticated session | <test name> |
| CS-2 | New clients are paired explicitly (one-time code on the host, revocable list of paired clients) | |
| CS-3 | The service binds to localhost by default; LAN exposure is an explicit setting, shown in the UI | |
| CS-4 | Browser requests: `Origin` and `Host` are checked against an allow-list (no CSRF, no DNS rebinding); WebSocket upgrades too | |
| CS-5 | Input is validated at the boundary (types, ranges, sizes); unknown fields are rejected | |
| CS-6 | Rate limits on login / pairing | |
| CS-7 | No secrets in logs; tokens stored hashed | |
| CS-8 | Safety limits are enforced server-side, after authentication and validation, never trusted from a client | |
| CS-9 | Loss of the controlling client or connection drives the output to the safe state | |

Threats this covers (from the review of the previous version): unauthenticated control of fixtures
from the LAN, cross-site requests from a web page to a local server, WebSocket hijacking.

## The link between host and output process (DMX-15)

The link of `crates/link` can change state, so the requirements apply to it. It is a loopback TCP
connection without HTTP; the tests are in `crates/link/tests/` (`auth_safety`, `messages_safety`,
`secret`, `local_only`) and `apps/output/tests/` (`link_safety`, `faults_safety`, `start`).

| ID | On the link | Test |
|---|---|---|
| CS-1 | Every connection passes a mutual challenge before any other message | `safety_link_message_before_challenge_closed`, `safety_link_replayed_answer_refused`, `safety_link_fake_output_process_fails_host_check` |
| CS-2 | Pairing is by user account: only a program that reads the secret file connects; a restart makes another secret and revokes every client | `every_start_makes_a_new_secret_and_replaces_the_file_whole`, `safety_link_wrong_secret_refused` |
| CS-3 | The listener binds to 127.0.0.1 and refuses another peer; no setting changes that | `safety_link_listens_on_loopback_only`, `safety_link_peer_that_is_not_loopback_refused` |
| CS-4 | No HTTP: a browser request breaks the length limit, and a browser cannot answer the challenge | `safety_link_http_request_closed` |
| CS-5 | Length, kind, size, range and form are checked before use; unknown venue fields are refused | `messages_safety.rs`, `fuzz_read.rs`, `safety_broken_messages_are_refused_and_the_state_stays` |
| CS-6 | A failed challenge delays the next accept by 1 s; connected clients keep their timing | `safety_link_failed_challenge_delays_next_accept`, `safety_link_failed_challenge_leaves_connected_host_alone` |
| CS-7 | The secret is in no message, log line or error. It is stored readable, in a file for the user only, because both ends need it | `safety_link_secret_appears_in_no_text`, `safety_link_secret_folder_wider_than_0700_refuses_start`, `safety_link_secret_file_wider_than_0600_refuses_start` |
| CS-8 | The safety check runs in the output process on every request | `safety_steps_off_move_into_keep_out_stops_at_edge`, `safety_no_lit_frame_during_engine_blackout_for_any_change` |
| CS-9 | A closed connection or a silent host gives blackout | `safety_killed_host_blacks_out_at_next_update`, `safety_silent_host_blacks_out_within_one_second`, `safety_closed_connection_blacks_out_at_fault_stage` |

Open on Windows: the output process does not check the access list of the secret folder (E-004).
