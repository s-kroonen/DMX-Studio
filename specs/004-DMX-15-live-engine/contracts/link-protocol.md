# Contract: the link between host and output process (DMX-15)

Message table, challenge and limits: [data-model.md](../data-model.md), "Link". Transport and
security: [research.md](../research.md) R-2.

## Order

1. The output process starts with normal blackout, makes a new secret, writes the secret file
   (and on Linux checks its permissions), and listens on `127.0.0.1:<port>`.
2. A client connects. The output process sends `Challenge`. The client reads the secret file and
   sends `Answer` with its role. A wrong answer, a peer that is not loopback, a full role or no
   answer within 1 s: `Refused`, then the connection closes. Otherwise the output process sends
   `Proof`; a client that finds the proof wrong closes the connection and reports a false output
   process. After a wrong answer or no answer the listener waits 1 s before the next accept
   (FR-029), so a client waits longer than that for `Challenge`.
3. A host sends `Venue`. The output process builds it with `Venue::build`, answers
   `VenueProblems`, and replaces its safety check with `SafetyCheck::update_venue`. Until the first
   venue every frame is a normal blackout.
4. The host sends one `Request` per universe and update; `Blackout`, `Release` and `ZoneProtection`
   at any time. The output process sends `Status` to every client after every change of the period
   in use or the blackout state, and once a second; to each watcher it sends the latest `Frame`.
5. A clean stop: the host sends `Bye`, then closes. The output process takes a normal blackout,
   which the first request of the next host lifts (FR-022).

## Guarantees

- No message changes state before the challenge passes and every check of its kind passes; a
  refused message leaves the venue, the latest requests, the blackout state and the zone
  protection as they were (FR-021, FR-025).
- A watcher cannot change state; every message other than `Answer` from a watcher is refused
  (FR-026).
- A length above the limit of its kind closes the connection without reading the payload.
- When the host's connection closes without `Bye`, the next update is a blackout at the venue's
  fault stage; without a request for 250 ms on an open connection, within 1 s; after `Bye`, a
  normal blackout (FR-022, `OutputLoop::source_stopped`).
- The listener accepts peers on the loopback address only (FR-024).
- A failed challenge never delays a connected host or watcher (FR-029).
- `ZoneProtection` with `on = false` counts as from the host (DMX-14 `Origin::Host`): only the host
  role reaches it.
- The secret never appears in a message, a log line or a report (FR-027).
- The protocol version is part of the signed text (`dmx-link/1`); another version fails the
  challenge.
