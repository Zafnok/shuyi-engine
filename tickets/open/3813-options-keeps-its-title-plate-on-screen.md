---
id: "3813"
title: Options keeps its title's plate on the screen
type: bug
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3813 — Options keeps its title's plate on the screen

## Context

- **The game ticket:** game#1460
  ([`tickets/open/1460-window-frames-stay-on-screen-and-dont-overlap-their-neighbours.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1460-window-frames-stay-on-screen-and-dont-overlap-their-neighbours.md)):
  in its picture look, every window's frame and title plate lie whole on
  the screen. Nick OK'd this engine ticket (2026-12-03).
- **The job in one sentence:** a full-screen settings panel with many
  rows rises toward the top of the screen, and its title's plate must
  still show whole when it gets there.
- **Friction numbers:** no friction review: a placement bug found by the
  game's guard test (`frames::guard`, game#1460).
- **The generic shape:** `screens/options/glyph.rs`'s `panel` lets the
  panel rise to `TOP_MIN` (row 0) when its rows don't fit under `PANEL`'s
  top. Its title sits on its top border. When the game's
  `GameData::panel_look` gives the panel a `TitlePlate`
  (`frame::draw`), the plate reaches `text_top` picture pixels (times its
  zoom) above the title's row, so on row 0 its top is cut by the screen
  (in the game, 8 of its 32 console pixels). A `PanelFrame` at the
  screen's edge is pulled in whole (`panel_border`); a plate isn't, and
  pulling it down puts its rim across the title (game#1380 tried it).
  The fix is the panel's place: while its look has a plate, it rises no
  higher than the row where the plate fits (row 1 for any plate that
  reaches less than a row above its title), and its rows scroll there as
  they do at `TOP_MIN` today.
- **An example outside tactics:** a farming game's settings screen in a
  framed, plated look, with as many rows as this game's (audio, controls,
  accessibility), on a 32-row console.
- Other engine screens checked by the game's guard: key bindings, the
  profile screen and the layout picker keep their titles off row 0 and
  pass.

## Nick input

None.

## Scope

**In:**
- `screens/options/glyph.rs`: the panel's highest row depends on its
  look: with a `TitlePlate`, the first row whose plate lies inside the
  buffer (`TOP_MIN` stays the highest without one, so the glyph look and
  the game's snapshots are unchanged); the rows scroll at that height.
- A test: a look with a plate and enough rows to rise: the plate's whole
  extent, computed from the title's row, `text_top` and the plate's
  picture height at its zoom (as `GlyphBuffer::title_plate` lays it
  out), lies inside the buffer, and each of its slices (caps and body)
  has a sprite there. Checking only the sprites drawn is not enough: a
  slice wholly past the buffer's top is dropped and leaves no sprite to
  fail. Without a plate the panel still reaches `TOP_MIN`.

**Out (do not do):**
- Pulling a plate in at the screen's edge (its rim would cross the
  title).
- The other screens: they don't put a titled panel on row 0.
- The game's side: game#1460 asserts that Options' title plate is the
  only thing its guard finds on Options; the game's pin move after this
  ticket turns that into its full guard.

**Estimated size:** about 30 lines and 40 of tests.

## Implementation steps

1. `panel(view, buf)` takes the look (or whether it has a plate and how
   far it reaches above its title) and computes the top it may rise to.
2. The test above.

## Acceptance criteria

- [ ] In a look with a title plate, Options' plate lies whole on a
      100 × 32 buffer with the game's row count (about 25 rows): its
      expected extent inside the buffer and every slice drawn, not only
      the sprites that remain.
- [ ] Without a plate the panel places as today (snapshots unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the panel's place with and without a plate, at the highest it
  rises.

## Completion notes

*(Filled in by the session that completes the ticket, with the game PR
that moves the pin.)*
