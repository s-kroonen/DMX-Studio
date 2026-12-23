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
   process.
3. A host sends `Venue`. The output process builds it with `Venue::build`, answers
   `VenueProblems`, and replaces its safety check with `SafetyCheck::update_venue`. Until the first
   venue every frame is a normal blackout.
4. The host sends one `Request` per universe and update; `Blackout`, `Release` and `ZoneProtection`
   at any time. The output process sends `Status` to every client after every change of the rate
   in use or the blackout state, and once a second; to each watcher it sends the latest `Frame`.
5. A clean stop: the host sends `Blackout`, then `Bye`, then closes (plan, owner choice 3).

## Guarantees

- No message changes state before the challenge passes and every check of its kind passes; a
  refused message leaves the venue, the latest requests, the blackout state and the zone
  protection as they were (FR-021, FR-025).
- A watcher cannot change state; every message other than `Answer` from a watcher is refused
  (FR-026).
- A length above the limit of its kind closes the connection without reading the payload.
- Without a request for 250 ms, after `Bye`, or when the host's connection closes, the output
  process reaches blackout at the venue's fault stage within 1 s (FR-022, DMX-14 `OutputLoop`).
- The listener accepts peers on the loopback address only (FR-024).
- `ZoneProtection` with `on = false` counts as from the host (DMX-14 `Origin::Host`): only the host
  role reaches it.
- The secret never appears in a message, a log line or a report (FR-027).
- The protocol version is part of the signed text (`dmx-link/1`); another version fails the
  challenge.
