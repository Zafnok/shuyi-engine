---
id: "2170"
title: "A game keeps its things in shuyi-core's Arena<T>, with generational ids that save, load and dump the same"
type: feature
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2170 — The arena: `Arena<T>` and generational `Id<T>` in shuyi-core

> **Before 1.0** (Nick, 2026-12-01, `docs/decisions.md`, *what 1.0 is for*): Nick: "I want to consolidate all similar types we need before mvp". Split off 2139 at its size valve (2139's **Split:** line), with its milestone (MVP) and tier (1): the first release (2005) and 1119 wait for it.

## Context

ADR-0003 §4 names `shuyi_core::arena::Arena<T>`: a tick stage keeps its
things as plain structs in an arena with generational ids, iterated in
id order, with serde and a text dump. It doesn't exist. 2139 was to
write it beside the numbers; at 1,411 counted lines before the arena,
2139 passed its split point (1,100) and the arena moved here. 2139
wrote the numbers (`Fixed<F>`, `Fx`, `FxVec2`, `FxRect`, `Angle`) and
ADR-0191, whose §8 says the arena is this ticket's.

ADR-0189 (2904, done: an opt-in ECS of our own beside the arena), §3,
§7 and §8, sets what the arena shares with `shuyi-ecs` (2107): the id's
`u64` encoding, a dump that keeps the free slots, iteration in id
order, no shared trait, and `insert_at` left to 2169.

The game: Visions of Shuyi names no `Arena` but in its copy of the
skill pack (`.claude/skills/shuyi-stage-field/SKILL.md`). Everything
here is new and additive.

## Nick input

None (technical). Nick put the arena in the first release with 2139
(2026-12-01).

## Scope

**In:**
- **`shuyi_core::arena`** (`crates/core/src/arena.rs` and a folder for
  its tests), `no_std` with `alloc`:
  - `Arena<T>` with generational `Id<T>`: an index and a generation,
    both `u32`, read through `index()` and `generation()`. `Clone`,
    `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` and `Debug`
    written by hand, so `T` needs none of them. `Ord` is the index
    first ("id order").
  - `insert`, `remove` (returning the value), `get`, `get_mut`,
    `contains`, `len`, `is_empty`, `clear`, and iteration, shared and
    mutable, in id order (`iter`, `iter_mut`, `ids`, `IntoIterator` for
    `&Arena<T>` and `&mut Arena<T>`).
  - A removed slot's generation goes up by one, and the slot goes on a
    free list that `insert` takes from, last freed first. A slot whose
    generation would wrap past `u32::MAX` is retired (never reused), so
    an old id never names a new value.
  - `clear` frees every live slot as `remove` does, so ids from before
    it stay dead.
  - **serde:** `Id<T>` serializes as one `u64`, the generation in the
    high 32 bits and the index in the low 32 (ADR-0189 §3, the encoding
    of `shuyi-ecs`'s `Entity` and 2705's `UnitId`). `Arena<T>` keeps its
    slots (each one's generation and value or none) and its free list,
    so after a save and a load the next `insert` returns the same id it
    would have; a load checks the free list against the slots and fails
    with a message naming the slot.
  - **The dump:** `dump() -> String`, one line per live entry in id
    order, `#<index>.<generation> <Debug of T>`, for tests and agents
    (`T: Debug` on that method alone).
  - `Arena<T>` names no ECS and shares no trait with `World` (ADR-0189
    §4). `Arena::insert_at`, for scenes that keep ids, is 2169's.
  - Re-export `Arena` and `Id` from `crates/core/src/lib.rs`.
- **Determinism:** a row in `crates/core/tests/golden/fx.ron` (2139's
  table): the `state_hash` of the dump and of the RON of an arena after
  a fixed script of inserts and removes, checked on x64, ARM64 and
  wasm32 by CI as the table is.
- **Public types (ADR-0039):** `Arena<T>` and `Id<T>` have private
  fields (kind 8, `private` in `tools/exhaustive.ron` if `cargo xtask
  api` lists them).
- **ADR:** none new: ADR-0003 §4, ADR-0189 §3 and §8 and ADR-0191 §8
  hold the design. Record in the completion notes any choice they
  don't (the retired slots).

**Out (do not do):**
- `Arena::insert_at` and scenes for the arena (2169);
- an ECS (2107) and measuring stores at scale (2705);
- moving 2137's example onto the arena (1119).

**Estimated size:** about 650 lines (code 300, tests 300, docs 50).

## Implementation steps

1. Read ADR-0003 §4, ADR-0189 §3, §4, §7 and §8, and ADR-0191.
2. Write `Arena<T>` and `Id<T>`, with their serde forms and the dump.
3. Property tests: a random script of inserts and removes against a
   model (a `BTreeMap` of the live ids): ids are never reused while
   live, `get` of a removed id is `None`, iteration is in id order, and
   a save and load (RON) gives the same next id and the same dump.
4. A snapshot (`insta`) of the dump of a small arena of a struct.
5. The golden rows, blessed with `cargo xtask golden --bless`.
6. Re-export, and run `cargo xtask check-no-std` and the
   `thumbv7em-none-eabihf` build of `shuyi-core`.
7. The book's *Rules as commands* chapter (2802) says in a few lines
   where a real-time game keeps its things, or a `Book:` line says why
   not.

## Acceptance criteria

- [ ] `Arena`'s ids are never reused while live, iteration is in id
      order, and a save and load gives the same next id (property
      tests).
- [ ] `Id<T>` serializes as one `u64`, the generation high (a unit
      test of its RON).
- [ ] A slot at generation `u32::MAX` is retired when removed (a unit
      test).
- [ ] The dump's snapshot is committed, one line per live entry.
- [ ] The arena's golden rows match in CI's `test` (x64, ARM64) and
      `determinism` (wasm32) jobs.
- [ ] `shuyi-core` builds for `thumbv7em-none-eabihf`, and
      `cargo xtask check-no-std` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: ids, order, save and load against a model.
- Unit: the id's `u64`, a retired slot, a load with a bad free list.
- Snapshot: the dump.
- Golden: the arena's rows in `fx.ron` on x64, ARM64 and wasm32.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
