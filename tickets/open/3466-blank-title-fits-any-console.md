---
id: "3466"
title: "The `blank` template's title lays its rows out from the console's height, so a game with a short console keeps it"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3466 — The `blank` title fits any console

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
The `blank` template's title
(`templates/shuyi-default/base/crates/game/src/title.rs`) draws its box at
row 8, the name at 9, the subtitle at 12 and the play line at 15: rows of
the default console. `examples/snake`'s console is 15 rows (`ConsoleSpec::
text(50, 15)`, to fit the Playdate at scale 1), where row 15 is off the
screen, so snake rewrote the whole title (44 code lines) to move the rows
to 3, 4, 7 and 10, and to add one line on steering. A game on any short
console (a Playdate game, a game in a small window) does the same.

## Nick input

None.

## Scope

**In:**
- `title.rs`: the rows from `buf.height()`: the block (box, subtitle,
  play line) centred in the height, the help on the last row, as today on
  the default console (its snapshot unchanged there).
- A test that on a console of 15 rows every line is inside the buffer.
- `tools/line-budget.ron`: the `blank` cap stays (the change is a few
  lines); if the count passes it, the line moves into the engine instead
  (`AGENTS.md` rule 6).
- `examples/snake` keeps the base's title and adds its steering line
  (`title.steer`) as one row; its title snapshot may move by a row, which
  the PR shows.

**Out (do not do):**
- A title screen in the engine.

## Implementation steps

1. Lay the rows out from the height; keep the default console's picture.
2. Add the short-console test.
3. Move snake onto the base's title.

## Acceptance criteria

- [ ] The template's title snapshot on its default console is unchanged.
- [ ] On 15 rows, every line of the title is inside the buffer (a test).
- [ ] `examples/snake/src/screens.rs`'s title is the base's plus its one
      line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the 15-row layout.
- Snapshot: the default console's title, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
