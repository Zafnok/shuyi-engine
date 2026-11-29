---
id: "2298"
title: "`Formats` loads several files of different kinds at once, with every file's errors together"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2298 — Several files of different kinds, every error at once

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
A game on the short path reads its own part in its `own` function
(ADR-0036): `examples/snake/src/lib.rs`'s `own` (26 code lines) registers
two formats, loads `board.map` and `tuning.ron`, and when either fails
collects both files' errors by hand with a `match` over the two results,
so `cargo shuyi check` shows every problem at once and not the first. The
tutorial's last step (`site/tutorial/10-ship/crates/game/src/level.rs`,
`formats` and `read`) does the same. Every game with two files of its own
writes this `match`.

`Formats::load::<K>(bundle, id) -> Result<K, Vec<ContentError>>`
(`crates/assets/src/format.rs`, line 1108) reads one. 2233 (open) plans an
all-or-nothing helper over a folder of files of one kind; this is files of
different kinds, by name.

## Nick input

None.

## Scope

**In:**
- In `crates/assets/src/format.rs`, a way to load a tuple of kinds by
  their ids, each file's errors kept, and either all of them or every
  error: for example `formats.load_all::<(Board, Tuning)>(bundle,
  [BOARD, TUNING])`, or a small `Loads` collector (`let mut l =
  formats.loads(bundle); let board = l.load::<Board>(BOARD); let tuning
  = l.load::<Tuning>(TUNING); l.finish()?;`). Choose the shape that reads
  best at the call; tuples up to 4 if the first.
- A doc example, and the docs of `Formats::load` pointing to it.
- `examples/snake`'s `own` and the tutorial's `level.rs` moved onto it.
  The tutorial step's text (`site/content/learn/`) follows the code where
  it quotes it.

**Out (do not do):**
- Folders of one kind: 2233.
- Changing `Formats::load`'s results.

## Implementation steps

1. Write it with its doc example.
2. Unit tests: both files good; one bad (its errors only); both bad (both
   files' errors, in the order given).
3. Move snake and the tutorial onto it; their tests pass unchanged.

## Acceptance criteria

- [ ] Loading two files of two kinds, both bad, returns both files'
      errors in one `Vec`.
- [ ] `examples/snake/src/lib.rs`'s `own` has no `match` over two results.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the three cases above.
- Snake's and the tutorial's own tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
