---
id: "2162"
title: "`Dir::opposite` in the core, and Snake's rules on it and on the engine's `ActionIds::id`"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2162 — `Dir::opposite`, and Snake on it and on `ActionIds::id`

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`),
which counts every item of `examples/snake` and names the engine change
that takes each one an author shouldn't have to write. Two of its
**real-time grid** rows, 16 code lines, are this ticket:

- `rules::opposite` (8 lines): the way back from a `Dir`. `Dir`
  (`crates/core/src/grid.rs`, line 60) has `delta` and `ALL` but no
  opposite. Any game on a grid in real time that refuses a turn back into
  its own neck writes it: a snake, a light-trail game (2788), a maze chase
  (2776).
- `rules::id` (8 lines): an action's place in `UiAction::ALL` as an
  `ActionId`. The engine already has it: `ActionIds::id`
  (`crates/ui/src/tick.rs`, line 43), for every `ActionSet`. Snake's rules
  copy it.

## Nick input

None.

## Scope

**In:**
- `Dir::opposite(self) -> Dir`, a `const fn` in `crates/core/src/grid.rs`,
  with its doc and a test that each direction's opposite is the one its
  `delta` negates, and twice is itself.
- `examples/snake/src/rules.rs`: `opposite` removed, `Dir::opposite` used;
  `id` removed, `turns_of` built with `ActionIds::id` (`use
  shuyi::ui::tick::ActionIds`, or the prelude's path if it has one). The
  rules crate stays pure: `shuyi::ui::tick` is in `shuyi`, which snake
  already uses in its rules (`UiAction`, `ActionSet`).

**Out (do not do):**
- Any other change to Snake: the other rows of 2921's table are other
  tickets'.

## Implementation steps

1. Add `Dir::opposite` and its test.
2. Move Snake onto it and onto `ActionIds::id`; its golden test
   (`tests/golden.rs`) and its records must pass unchanged.
3. `cargo xtask template-lines examples/snake`: code down by about 16.

## Acceptance criteria

- [ ] `Dir::opposite` exists, documented, tested.
- [ ] `examples/snake` has neither `fn opposite` nor `fn id`, and its tests
      (`cargo test -p snake`) pass with the golden table and records
      unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Dir::opposite` for the four directions, and its involution.
- Snake's own tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
