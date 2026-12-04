---
id: "3282"
title: "Draw order in the frame: sprites and overlays carry a sort key (z, y, order), and every painter draws each layer by it"
type: feature
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3282 — Draw order in the frame: sort keys on sprites and overlays

## Context

Nick, 2026-12-01 (`docs/decisions.md`, *what 1.0 is for*), asked
whether cameras, scrolling worlds and draw order join the first
release:

> "I think scrolling and zooming can be later, but Z-ordering should be
> mvp"

and asked whether 1.0 should leave room for cameras:

> "I would rather not account for them just so we have something to
> ship and we can break it later"

So 1120 is split. This ticket is its draw order, for 1.0. 1120 keeps
cameras, parallax, world pixels and viewports, at tier 2, and builds
its world layers on this ticket's sort key. Nothing here prepares the
frame for a camera: when cameras come, they may break the frame's API
(a breaking release, which Nick allows).

Today a frame's items (`crates/ui/src/frame/glyph_buffer.rs`) sit in
two layers, `Layer::Under` and `Layer::Over`, and are drawn in the
order a screen added them. A screen that wants "what is lower on screen
in front" (units and trees on a map, a party walking past a wall,
an isometric map's tiles) must add its items already sorted, and two
pieces of code that add items to the same layer can't agree on an
order. Every other 2D engine sorts: Godot's `z_index` and Y-sort,
Bevy's `Transform` z, Unity's sorting layer and order in layer.

3250 (the grid kit's piece painter) draws pieces by their feet's row by
adding them in that order. It does not need this ticket and does not
wait for it.

## Nick input

None. The decision above is the input.

## Scope

**In:**
- A `SortKey` in `shuyi_ui::frame`: `z` (a coarse band, such as ground,
  units, effects), then `y` (the console pixel row of the item's foot),
  then `order` (a tie-break the screen sets). Integers only. It follows
  ADR-0039 and ADR-0151 (a constructor that takes no two neighbouring
  numbers of the same type unnamed; `tools/constructors.ron` lists it).
- `Sprite` and `Overlay` carry a `sort: SortKey`. `Sprite::new` and
  `Overlay::new` keep their arguments and give the default key, so no
  game changes a line.
- A helper that sets `y` from a sprite's foot: the bottom row of
  `base` when it has one, else of `dest`.
- Every painter draws each layer's items by sort key, **stable**:
  items with equal keys keep the order they were added in. So a frame
  whose items all have the default key draws exactly as today. The
  painters are the raster (`shuyi_ui::frame::raster`, which `frame-png`
  uses), the renderer in `shuyi-app`, and any other painter of
  `GlyphBuffer` items the code has when the ticket starts. All of them
  call one sorting function, so they can't disagree.
- The sort runs once per frame, not once per painter.
- Snapshots: an item's line shows its sort key only when it isn't the
  default. So no snapshot in this repository or the game's changes.
- Whatever cuts and clips items (cells replacing items, `base`) keeps
  working on sorted items. Sorting changes only the order of drawing.
- **What is clicked is what is drawn on top.** `GlyphBuffer::hit_at`
  today picks the hit area registered last. Where a hit area belongs
  to a sorted item, it follows the item's draw order, so two items that
  overlap, added A then B but drawn B under A, give A's hit.

**Out (do not do):**
- cameras, scrolling, zoom between whole steps, parallax, world pixels
  and viewports: 1120, tier 2;
- leaving room in the frame for cameras (Nick, 2026-12-01): none;
- sorting across `Under` and `Over`. A layer stays a hard band: the
  key sorts inside one;
- sorting gizmos and the cells themselves: gizmos stay on top, cells
  stay between the two layers;
- the grid kit's piece painter and its clip mask (3250).

**Estimated size:** about 650 lines (code 200, tests 300, docs 150).

## Implementation steps

1. Add `SortKey`, the field on `Sprite` and `Overlay`, the helper, and
   their docs.
2. Write the one stable sort, and call it from every painter.
3. Add the sort key to snapshot lines, only when it isn't the default.
4. A test scene: twenty sprites added in a scrambled order, with keys
   from their feet, drawn by the raster and in `shuyi-app`; its snapshot
   and `frame-png` picture checked in.
5. Teach it in the book's chapter on the frame, and in the skill pack
   where it teaches sprites.

## Acceptance criteria

- [ ] Sprites added in any order draw lower-on-screen in front when
      their keys come from their feet: the test scene's snapshot and
      `frame-png` picture match the checked-in files.
- [ ] A frame whose items all have the default key draws exactly as
      before: no checked-in snapshot or picture changes.
- [ ] `frame-png` and the window draw the same pixels: the test scene
      goes on the render card (`shuyi_ui::frame::raster::card`, 2392),
      and 2018's `render` CI job passes.
- [ ] No break of the public API: CI's `api` job finds none.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the order of `z`, then `y`, then `order`; the foot helper with
  and without `base`; equal keys keep the order they were added in;
  `hit_at` over two overlapping items picks the one drawn on top.
- Property: for any list of items, the sort is a stable permutation,
  and the painters draw the same sequence.
- Snapshot: the test scene, and an unchanged older scene.

## Progress

- Steps 1-4: `SortKey` (`frame/glyph_buffer/sort.rs`), `sort` on `Sprite` and `Overlay`, `Sprite::foot` and `sorted_by_foot`; the buffer keeps items in draw order as they are added (one `draw_position`), so painters are unchanged; hits of items (`Hit::drawn_as`, `add_hit`); snapshot ` sort=`; card's twenty sorted sprites and the cli picture. ui tests pass. Next: step 5 (book, skills), ADR-0196, tools/exhaustive.ron.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
