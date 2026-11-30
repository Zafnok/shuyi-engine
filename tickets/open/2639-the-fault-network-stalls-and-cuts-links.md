---
id: "2639"
title: "The fault network stalls and cuts links, the reliable channel included, and the room tests say what network they run on"
type: feature
milestone: "Engine: networking"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2623"]
nick_input: none
completed:
---

# 2639 — The fault network stalls and cuts links

## Context

Split from 2623 at its size valve (past 1,000 lines). 2620 built the
seeded faults of the memory network (`crates/net/src/faults.rs`,
`crates/net/src/memory.rs`), and 2614 and 2621 the rooms and clients
its tests run (`crates/net/tests/rooms.rs`). A retro of PRs #489–#680
(2026-11-28) found that the fault network spares the frames: `Faults`
loses, duplicates and reorders only `Unreliable` messages, a
`Reliable` message is only delayed (`Shared::send` in `memory.rs`), and
only an endpoint can disconnect (`Shared::disconnect`). The room's
frames take the reliable channel, so `tests/rooms.rs`' `bad_network`
("they spare the reliable channel, which the frames take") is a network
that only delays them, and the three tests using it test delays, not
stalls or cut links.

2623 (done) bounds a room's catch-ups and a client's queue: past
`FAR_BEHIND` (60) steps waiting, a `RoomClient` drops its queue and
resyncs. It tested a 10-second stall by a player that reads nothing for
150 steps and then everything at once; this ticket makes the network do
it, and adds the stalls and cuts the retro asked for.

2623's session wrote this ticket's code before the split, on the local
branch `t2639-link-faults`, stacked on 2623's branch: a session may
start from it (merge `main` in once 2623 is merged) or write it afresh.

`grep -rnw` over `tickets/open` for `Faults` and `MemoryNetwork`: 2529
(parked) maps its `NetConditions` onto `Faults`' fields and may add the
new ones when it starts; 2617 re-exports `MemoryNetwork`. Each reads an
added field (`Faults` is `#[non_exhaustive]`) and none changes. 2616
runs rooms over sockets and is blocked by this ticket.

## Nick input

None.

## Scope

**In:**
- **Network-side faults** (`faults.rs`, `memory.rs`), additive on the
  `#[non_exhaustive]` `Faults` with `with_`/getter pairs:
  - `with_stall(per_mille, steps)`, `stall()`, `stall_steps()`: a send
    on a direction of a link that isn't stalled may stall that direction
    for `steps` steps from the next, holding every delivery due on it
    (`Reliable` included, a close and a `Connected` too), then
    delivering them in order at the step after. The other direction
    runs on: a room lets a peer go after 5 seconds of silence, so a
    stall both ways longer than that is a cut, not a stall;
  - `with_cut(per_mille)`, `cut()`: each open link may be cut at the end
    of each step, both ends told at the next step as a `Disconnected` of
    `DisconnectReason::Error`, and what was on its way on it, both ways,
    thrown away; `connect` links a cut pair again (a pair an endpoint
    closed stays closed, as now);
  - draws for them are made only when they are on (a chance, and for a
    stall steps, above 0), so every existing seed gives the same
    deliveries as today; the struct's and `MemoryNetwork`'s docs list
    the draws in order.
- **The room tests say what they test** (`crates/net/tests/rooms.rs`):
  `bad_network` becomes `delaying_network` with its doc unchanged, and
  the tests using it are renamed `…_on_a_delaying_network`. New tests
  run on a network with stalls and cuts (below).
- Docs in their homes (the `document` skill): `Faults`' and
  `MemoryNetwork`'s docs; a `Behaviour:` line in the completion notes
  only if a seed's deliveries change (they must not).

**Out (do not do):**
- The room's and the client's bounds: 2623 (done).
- Sockets and the server: 2616. A native client: 2617.
- Peers in one headless run with network conditions: 2529 (parked).

**Estimated size:** about 650 lines (code 250, tests 350, docs 50).

## Implementation steps

1. `faults.rs`: the `stall`, `stall_steps` and `cut` fields, their
   setters (chances clamped to 1,000) and getters, and the struct's doc.
2. `memory.rs`: a link's state (open, closed by an end, cut); each
   direction's last stalled step; the stall draw at a send; holding a
   stalled direction's deliveries in `step`; the cut draws at the end of
   `step`; `connect` linking a cut pair again; the docs' list of draws.
3. Unit tests in `memory/tests.rs`; the property tests in
   `tests/faults.rs`; the renames and the new tests in `tests/rooms.rs`.

## Acceptance criteria

- [ ] With stalls and cuts off, `MemoryNetwork`'s deliveries for the
      seeds of the existing tests in `crates/net/tests/faults.rs` are the
      same as before (those tests pass unchanged, the pinned session's
      hash included).
- [ ] A client whose link stalls for 10 seconds of steps (`with_stall`,
      the server's direction only) resyncs once it is `FAR_BEHIND` steps
      behind, is equal to the room at its next hash check after the
      catch-up, and its queue never holds more than `FAR_BEHIND` steps.
- [ ] Three clients on a network with stalls and cuts (`with_stall` and
      `with_cut` on, seeded) over ten rounds: each client cut is a bot's
      seat at the next step, each is linked again by `connect` with a new
      client, and every client keeps the room's hash at each check after
      its catch-up.
- [ ] No test in `crates/net/tests/rooms.rs` is named for a "bad"
      network that only delays.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Faults`' new setters and their clamps; a stall and a cut draw
  only when on; a stall holds one direction, `Reliable` included, and
  delivers in order after; a cut tells both ends at the next step and
  throws away what was in flight; `connect` links a cut pair again but
  not one an end closed.
- Property: for any seed with cuts and stalls off, deliveries equal
  today's; for any seed with them on, `Reliable` messages on a link
  that isn't cut arrive in order, none lost, and on one cut those that
  arrived are the first sent.
- Integration (`tests/rooms.rs`): the criteria above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
