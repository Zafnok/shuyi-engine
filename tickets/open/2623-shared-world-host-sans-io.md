---
id: "2623"
title: "A shared world in shuyi-net: many players' commands applied in order on a world's steps, a journal of what was applied, and an ADR for the sync model"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["2790", "2791"]
nick_input: none
completed:
---

# 2623 — A shared world in shuyi-net, sans-IO

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): after trails, the
  next example is *delve*, a first-person online dungeon world for
  dozens of players at a peak (3601–3609). It waits until trails is
  built fully, so this ticket waits for 2790 (trails online) and 2791
  (trails measured): both teach what a server costs before a second one
  is built.
- **Rooms don't fit a world.** `shuyi_net::room` (2614, done) is a
  server that broadcasts every seat's input each step, for at most
  `shuyi_core::tick::MAX_SEATS` (8) seats, and every client runs the
  whole simulation (ADR-0155). A shared world has dozens of players,
  each sees only what is near, hidden things (a chest's contents, a
  monster's numbers) must stay on the server, and players come and go
  for weeks. So the server holds the one copy of the world, applies
  each player's commands, and sends each player only a view.
- ADR-0006 §9 says "MMO is research, not a promise" (1150). Dozens of
  players on one server is not MMO scale: no zones, no shards, no
  interest grid. This ticket writes the ADR that says so, and 1150
  (parked) builds on it if MMO scale is ever wanted.
- What exists, checked on this commit: `shuyi_core::TurnRules`
  (`crates/core/src/turn.rs`: `check`, `apply`, `legal_commands`,
  `outcome`) is for one game with one side to move; `shuyi_net`
  (`crates/net/src/lib.rs`) has `PeerId`, `Channel`, `NetEvent`,
  `Transport`, `MemoryNetwork`, and `room::{Room, Outbox, RoomClient}`.
  `shuyi-net` has no outside crate today (its `Cargo.toml`: "No outside
  crate: the crate is pure"); `shuyi-core` already uses `serde`, and
  `postcard` is in `Cargo.lock`.
- `grep -rnw` over `tickets/open` for `WorldRules`, `World`,
  `WorldClient`, `PlayerId` and `Journal`: only this ticket's set (2624
  adds the views and `WorldClient`; 2625 the `AccountId` a player joins
  with; 2627 chat beside the world; 2628 hosts it; 2629 writes the
  journal to disk; 3603 implements `WorldRules` for delve). 1150 (parked)
  sketches zones and persistence for MMO scale; it is amended to read
  this ADR.

**Who uses it** (ADR-0033 §17's bar): a dungeon world (delve), a
persistent farming town where neighbours visit, a shared building or
pixel-canvas game, a slow strategy game played over weeks (a move a
day), an online card shop or trading board. None of them fits rooms of
eight that restart.

## Nick input

None.

## Scope

**In:**

- **An ADR** (`write-adr` skill), "A shared world: the server holds the
  world, applies players' commands in its order on fixed steps, and
  sends each player a view". It records:
  - the model above, and why not rooms (2614) or snapshots and rollback
    (1147): hidden state, dozens of players, a world that lives for
    weeks;
  - determinism as the contract still (ADR-0006 §2): the world is a pure
    state machine, and its journal (the commands in the order applied,
    and the steps between them) replays to the same state hash on every
    target;
  - the byte form of commands, views and the journal. Recommended:
    `serde` with `postcard` (both MIT OR Apache-2.0; `postcard` is
    already in `Cargo.lock`), added to `shuyi-net` with their lines in
    `tools/layers.ron`; the alternative is a `Wire` trait of the crate's
    own as `shuyi_core::tick::bytes` has. The ADR picks one and says
    why;
  - the scale it is for (dozens to a few hundred players on one
    process) and what it leaves to 1150 (zones, shards, interest grids).
- **`shuyi_net::world`**, pure (no I/O, no clock, no threads, no
  floats):
  - **`pub trait WorldRules`**, what a game gives:
    - `type Command`, `type Event`, `type Player` (the game's per-player
      state, kept by the world), each with the chosen byte form;
    - `const STEPS_PER_SECOND: u32` (delve: 4);
    - `fn arrive(&mut self, id: PlayerId, player: Option<Self::Player>)
      -> Self::Player`: a player joins; `None` is a first visit, which
      makes a new player's state; `Some` brings the state kept while
      they were away (2629 keeps it);
    - `fn depart(&mut self, id: PlayerId) -> Self::Player`: a player
      leaves (or goes silent); the game takes them out of the world and
      hands back what to keep;
    - `fn check(&self, id: PlayerId, command: &Self::Command) ->
      Result<(), Refused>` and `fn apply(&mut self, id: PlayerId,
      command: &Self::Command, rng: &mut SimRng) -> Vec<Addressed<Self::Event>>`:
      a command from one player; `Refused` carries a text key for the
      player;
    - `fn step(&mut self, rng: &mut SimRng) -> Vec<Addressed<Self::Event>>`:
      the world's own time (monsters move, a battle's time to choose
      runs out, a floor reshapes);
    - `fn hash(&self) -> u64`, through `shuyi_core`'s state hash.
  - **`Addressed<E> { to: Audience, event: E }`**, with `Audience::{One(PlayerId),
    Some(Vec<PlayerId>), All}`: the game says who hears an event, so a
    hidden event never leaves the server for the wrong player.
  - **`PlayerId(u32)`**, handed out by the host, never reused within a
    world's life; a returning account (2625) gets its old id back from
    the host's table.
  - **`World<R: WorldRules>`**, the host side, without I/O:
    - `World::new(rules: R, seed: u64)`: the world's own `SimRng` from
      `seed`, passed to `apply` and `step`;
    - `join(&mut self, key: JoinKey, kept: Option<R::Player>) ->
      PlayerId` and `leave(&mut self, id)`. `JoinKey` is opaque bytes
      the host is given (2628 passes the `AccountId` of 2625), so this
      module knows nothing of accounts;
    - `command(&mut self, id, bytes: &[u8])`: decoded and queued; a
      bad decode is dropped and counted, never a panic;
    - `advance(&mut self) -> Outbox`: applies the queued commands in the
      order they were queued, checking each first (a refusal goes back
      to its sender only), then calls `step` once. One `advance` is one
      world step; the host calls it `STEPS_PER_SECOND` times a second;
    - **limits**, in `WorldConfig` (`#[non_exhaustive]`, with
      `Default`): at most `commands_per_step` per player (default 4;
      the rest are dropped and counted), and `max_command_bytes`
      (default 512);
    - `stats() -> WorldStats` (players, commands applied, refused,
      dropped, the last step's number).
  - **`Journal`**: every `advance` appends one entry: the step number,
    and the joins, leaves and commands in the order applied, each with
    its `PlayerId`. `World::replay(rules, seed, kept, &[Entry])` rebuilds
    the world; its hash equals the original's at every step. 2629 writes
    entries to disk; here they are values.
  - **`Outbox`**: events addressed to players, already split per
    player. 2624 adds each player's view patch to it; until then, an
    `Outbox` holds events and refusals only.
- **`testing` feature**: `world::testing::Tag`, a tiny world game (a
  grid where players walk, pick up and drop a flag, and see who is in
  their row), for the tests of this module and those built on it (2624,
  2628), as `room::testing::Dots` is for rooms.

**Out (do not do):**
- Views and their patches, `WorldClient` (2624).
- Accounts and sign-in (2625, 2626); chat (2627).
- Sockets, the clock, files (2628, 2629).
- Zones, shards, moving between servers, an interest grid (1150,
  parked).
- Changing `room` or the director: rooms stay as they are.

The new public types: `WorldConfig` and `WorldStats` are
`#[non_exhaustive]` (ADR-0039); `Audience` and `PlayerId` are left
exhaustive, listed in `tools/exhaustive.ron` as `closed` and `plain`.

**Estimated size:** about 1,400 lines (code 650, tests 550, the ADR and
docs 200).

**Split:** past 1,000 lines, split off the `Journal` and `replay` (step
5 and its tests) into a new ticket that 2629 then also waits for.

## Implementation steps

1. Read `crates/net/src/room.rs` and `room/host.rs` (how `Room` and
   `Outbox` are laid out and tested) and ADR-0155. Write the ADR.
2. Add the byte form the ADR picks (and the `tools/layers.ron` lines if
   outside crates join `shuyi-net`).
3. `world.rs`: `WorldRules`, `PlayerId`, `Audience`, `Addressed`,
   `Refused`, `WorldConfig`, `WorldStats`.
4. `world/host.rs`: `World`, `join`, `leave`, `command`, `advance`,
   `Outbox`; the limits.
5. `world/journal.rs`: `Journal`, `Entry`, `World::replay`.
6. `world/testing.rs`: `Tag`.
7. Docs: the module's doc comment with a worked example over
   `MemoryNetwork`, `docs/modules.md`'s `shuyi-net` row if its answers
   change, and the crate's README.

## Acceptance criteria

- [ ] The ADR exists, names this ticket, and is linked from ADR-0006's
      §9 as a later note ("a shared world of dozens: ADR-NNNN").
- [ ] A test plays `Tag` with 40 players joining and leaving over 2,000
      steps, and `World::replay` of its journal gives the same hash at
      every step.
- [ ] An event addressed `One(a)` reaches only `a`'s part of the
      `Outbox`; `All` reaches every player present at that step.
- [ ] A refused command reaches only its sender, with its text key, and
      changes no state (the hash is unchanged).
- [ ] A player's fifth command in one step (default limit 4) is dropped
      and counted; a command of 513 bytes is dropped and counted; bad
      bytes are dropped and counted; none panics.
- [ ] A player who leaves and joins again with the kept state gets the
      same `PlayerId` back (the host's table) and the same state.
- [ ] `cargo xtask check-layers` passes; the module denies float
      arithmetic.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871 writes delve's chapter).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870 teaches worlds).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `world/host/tests.rs` (order of application, refusals, limits,
  join and leave, audiences), `world/journal/tests.rs` (replay equals
  at every step; an entry out of order is an error, not a panic).
- Property (proptest): random joins, leaves and command bytes from up to
  64 players over 500 steps never panic, and replay always matches.
- Determinism: `shuyi-net` has no golden table yet (no `golden` in
  `crates/net` on this commit). Add `crates/net/tests/golden.rs` with
  `Tag`'s hash after 1,000 seeded steps, and a step for it in CI's
  `determinism` job on wasm32 beside the examples' tables.

## Completion notes
