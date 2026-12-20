# Contract: the link between host and output process (DMX-15)

Message table and limits: [data-model.md](../data-model.md), "Link". Transport: loopback TCP with a
token (research R-2, waiting for the owner's choice).

## Order

1. The output process starts with normal blackout, writes the token file and listens on
   `127.0.0.1:<port>`.
2. The host connects and sends `Hello` with the token. A wrong token or any other first message:
   `Refused`, then the link closes. A second host while one is connected: `Refused`, then that
   link closes; the first host is not affected.
3. The output process answers `Welcome`. The host sends `Venue`. The output process builds it
   with `Venue::build`, answers `VenueProblems`, and replaces its safety check with
   `SafetyCheck::update_venue`. Until the first venue every frame is a normal blackout.
4. The host sends one `Request` per update; `Blackout`, `Release` and `ZoneProtection` at any time.
   The output process sends `Status` after every change of the rate in use or the blackout state,
   and once a second.
5. A clean stop: the host sends `Blackout` at the venue's fault stage, then `Bye`, then closes.

## Guarantees

- No message changes state before every check of its kind passes; a refused message leaves the
  venue, the latest request, the blackout state and the zone protection as they were (FR-021).
- A length above the limit of its kind closes the link without reading the payload.
- Without a request for 250 ms, after `Bye`, or when the link closes, the output process reaches
  blackout at the venue's fault stage within 1 s (FR-022, DMX-14 `OutputLoop`).
- The listener accepts peers on the loopback address only (FR-024).
- `ZoneProtection` with `on = false` counts as from the host (DMX-14 `Origin::Host`): only a host
  with the token reaches it.
- The version in `Hello` and `Welcome` is 1; another version is refused.
