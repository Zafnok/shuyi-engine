---
id: "2623"
title: "A room bounds its catch-ups per peer, a client that keeps diverging or falls far behind says so and resyncs, and the fault network cuts and stalls reliable links"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2623 — Bounded catch-ups, a client that says it diverged, link faults

## Context

2614 built tick rooms (`crates/net/src/room/host.rs`), 2621 the client
that follows them (`crates/net/src/room/client.rs`), and 2620 the seeded
faults of the memory network (`crates/net/src/faults.rs`,
`crates/net/src/memory.rs`). A retro of PRs #489–#680 (2026-11-28) found
four holes, checked at `origin/main` on 2026-11-28. None is deployed
yet: no socket backend exists until 2616 and 2617.

- **A catch-up costs a round's history, and nothing bounds them.**
  `Room::receive` (`host.rs`, lines 282–286) queues the peer in `owed`
  on every `ClientMsg::Resync`, and `send_news` (lines 409–419) sends it
  a `Frame::Joined` holding `steps: self.log.clone()`, the whole round's
  log so far. A client may send `Resync` every step: one small message a
  step costs the server a whole round's history a step. An honest client
  whose sim isn't deterministic (a float, a `HashMap` order) fails the
  hash check every `HASH_EVERY` (15, `room.rs` line 57) steps, resyncs,
  and does so forever, and nobody is told. 2618's bandwidth estimate
  counts a full catch-up only on a join or a resync, so it holds only if
  resyncs are rare.
- **The client's queue has no bound.** `RoomClient::queue` (`client.rs`,
  line 87) is a `VecDeque<Frame>` that `on_frame` (line 161) pushes to
  without limit, and `advance` (line 170 on, `take` at line 187) applies
  at most 2 steps a tick while more than `BUFFER` (2) wait. A client that
  was stalled for 10 seconds at 30 steps a second is 300 steps behind and
  needs about 300 ticks to catch up, holding every frame meanwhile; a
  catch-up would reach the room's step at once.
- **A diverging client has no way to say so.** `Advance` (lines 22–35,
  `#[non_exhaustive]`) has `Stepped`, `Waiting`, `Resync` and `Closed`;
  a game can't tell one resync from the tenth.
- **The fault network spares the frames.** `Faults` loses, duplicates
  and reorders only `Unreliable` messages; a `Reliable` message is only
  delayed (`memory.rs`, lines 58–76), and only an endpoint can
  disconnect (the `Shared::disconnect` a `MemoryEndpoint` calls, line
  420). The room's frames take the reliable channel, so `tests/rooms.rs`' `bad_network`
  (lines 164–175: "they spare the reliable channel, which the frames
  take") is a network that only delays them, and the three tests named
  `…_on_a_bad_network` and those using it test delays, not loss, stalls
  or cut links.

`grep -rnw` over `tickets/open` for `Faults`, `RoomClient`, `Advance`
and `MemoryNetwork`: 2529 (parked) maps its `NetConditions` onto
`Faults`' fields and may add the new ones when it starts; 1147 (parked)
builds rollback on `RoomClient`; 2789 follows 300 steps through
`RoomClient`; 2617 re-exports `MemoryNetwork`. Each reads an added
field or variant (both types are `#[non_exhaustive]`) and none changes.
2616 runs these rooms over sockets and is blocked by this ticket: a
server should not face the internet with an unbounded catch-up.

## Nick input

None.

## Scope

**In:**
- **The room bounds catch-ups per peer** (`host.rs`, `room.rs`):
  - a peer gets at most one catch-up per `HASH_EVERY` steps: a `Resync`
    sooner is kept until then, not answered at once (one in `owed` per
    peer, as now);
  - at most `CATCH_UPS` (a `pub const` beside `HASH_EVERY`, 4) a round
    beyond its join's; past it the room lets the peer go: it leaves, its
    seat becomes a bot, and it is in `Outbox::drop`, as `drop_silent`
    does. The room can't tell why a peer asks, so it counts every
    catch-up; a client let go may join again (`Hello`, `Play`) and
    starts its count afresh;
  - `RoomStats` (`#[non_exhaustive]`) gains `catch_ups: u32` (sent this
    round) and the director's `Refusals` (`#[non_exhaustive]`) gains
    `desynced: u64`, the peers let go for it, so a server's stats show
    them (2616's `/stats` lists `DirectorStats`).
- **The client bounds its queue and says when it diverges**
  (`client.rs`):
  - past `FAR_BEHIND` steps waiting (a `pub const`, `HASH_EVERY * 4`,
    60), the client empties its queue, stops and returns
    `Advance::Resync`, as after a mismatch, instead of crawling at 2 a
    tick; frames past that bound are dropped, so the queue holds at most
    `FAR_BEHIND` steps and their frames;
  - a new `Advance::Desynced(Vec<u8>)`: the resync bytes, returned in
    place of `Advance::Resync` when this is the client's
    `CATCH_UPS`-th resync in the round of either kind, a mismatch or
    falling `FAR_BEHIND` (the client counts what the room counts, its
    join's catch-up left out, so mixed resyncs can't reach the room's
    bound before the warning), so the game can tell its player. The doc
    says the room will let it go at the next in the same round (the
    room counts a resync in the round it is in when the resync arrives,
    so one that reaches it after a new round starts counts there), and
    that a client whose
    resyncs were all for falling behind is too slow for the room, not a
    different build.
- **Network-side faults** (`faults.rs`, `memory.rs`), additive on the
  `#[non_exhaustive]` `Faults` with `with_`/getter pairs:
  - `with_cut(per_mille)`: each link may be cut at each step, both ends
    told as a disconnect at the next step, and what was in flight thrown
    away; `connect` links them again;
  - `with_stall(per_mille, steps)`: a link may stall for `steps` steps,
    holding every delivery on it, `Reliable` included, then delivering
    them in order;
  - draws for them are made only when they are on, so every existing
    seed gives the same deliveries as today; the struct's and
    `MemoryNetwork`'s docs list the draws.
- **The room tests say what they test** (`crates/net/tests/rooms.rs`):
  `bad_network` becomes `delaying_network` with its doc unchanged, and
  the tests using it are renamed `…_on_a_delaying_network`. New tests
  run on a network with stalls and cuts (below).
- Docs in their homes (the `document` skill): the crate docs of
  `room` (the catch-up bounds), `Advance`'s and `Faults`' docs, and the
  networking chapter of the book if it names resyncs; a `Behaviour:`
  line in the completion notes for the room letting a peer go after
  `CATCH_UPS` and the client resyncing when far behind. No break:
  `Advance`, `Faults`, `RoomStats` and `Refusals` are all
  `#[non_exhaustive]`.

**The first release (2005) and `shuyi-net`:** 2005 doesn't wait for this
ticket, but `shuyi-net` publishes in it only if this ticket is done
(`docs/decisions.md`, 2026-11-28). **Either order with 2005:** if 2005
is done first, `shuyi-net` wasn't published, and this ticket's PR says
the crate may now publish with the next release; if not, nothing more:
2005 publishes `shuyi-net` with the rest.

**Out (do not do):**
- Sockets, the server and its byte budget: 2616. The native client:
  2617.
- Sending a catch-up smaller than the log (a snapshot of the sim):
  rollback and snapshots are 1147's (parked).
- A desync report naming the first differing step: 2529 (parked).
- Turn games' lockstep: 1140 (parked).

**Estimated size:** about 1,200 lines (code 450, tests 600, docs 150).

**Split:** past 1,000 lines, split off the network-side faults
(`with_cut`, `with_stall`, their tests and the test renames) into a new
ticket written then with the `write-ticket` skill, blocked by nothing,
and add it to 2616's `blocked_by`.

## Implementation steps

1. `room.rs`: `CATCH_UPS` and `FAR_BEHIND`, documented.
2. `host.rs`: each seat's and watcher's catch-up count and the step of
   its last; `receive` and `send_news` keep the bounds; letting a peer
   go past them; `RoomStats::catch_ups`.
3. `director.rs`: `Refusals::desynced`, counted from the rooms' drops
   for it.
4. `client.rs`: the queue's bound, the resync when far behind, the
   resync count (both kinds) and `Advance::Desynced`.
5. `faults.rs` and `memory.rs`: cuts and stalls, drawn only when on.
6. `tests/rooms.rs`: the renames and the new tests; unit tests beside
   each change.
7. The docs and the `Behaviour:` lines.

## Acceptance criteria

- [ ] A client that sends `Resync` every step for 300 steps gets at most
      one catch-up per `HASH_EVERY` steps, and after `CATCH_UPS` of them
      is let go: it is in `Outbox::drop`, its seat is a bot, and
      `Refusals::desynced` is 1.
- [ ] The bytes the room sends to that client over those 300 steps are
      at most `CATCH_UPS + 1` catch-ups plus its steps (measured from the
      encoded frames).
- [ ] An honest client of a sim that differs from the room's (a test
      `RoomGame` whose client sim adds 1 to its hash at step 20) returns
      `Advance::Resync` at its first mismatches and
      `Advance::Desynced` at its `CATCH_UPS`-th, and the room then lets
      it go.
- [ ] A client that resyncs three times for falling `FAR_BEHIND` and
      then has one mismatch returns `Advance::Desynced` at that
      mismatch, before the room lets it go (test).
- [ ] A client whose link stalls for 10 seconds of steps (`with_stall`)
      resyncs once it is `FAR_BEHIND` steps behind, is equal to the
      room at its next hash check after the catch-up, and its queue
      never holds more than `FAR_BEHIND` steps.
- [ ] Three clients on a network with stalls and cuts (`with_stall` and
      `with_cut` on, seeded) over ten rounds: each client cut is a bot's
      seat at the next step, and every client still linked keeps the
      room's hash at each check after its catch-up.
- [ ] With cuts and stalls off, `MemoryNetwork`'s deliveries for the
      seeds of the existing tests in `crates/net/tests/faults.rs` are the
      same as before (those tests pass unchanged).
- [ ] No test in `crates/net/tests/rooms.rs` is named for a "bad"
      network that only delays.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the room's catch-up spacing and count, its reset at a new round;
  the client's queue bound, its far-behind resync, its resync count
  and `Desynced`; `Faults`' new setters and their clamps.
- Property: for any seed with cuts and stalls off, deliveries equal
  today's; for any seed with them on, `Reliable` messages on a link
  that isn't cut arrive in order, none lost.
- Integration (`tests/rooms.rs`): the criteria above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
