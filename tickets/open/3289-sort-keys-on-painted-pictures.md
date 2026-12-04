---
id: "3289"
title: "Painted pictures and atlas sprites carry a sort key, so an atlas's units draw lower-on-screen in front"
type: feature
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3282"]
nick_input: none
completed:
---

# 3289 — Sort keys on painted pictures and atlas sprites

## Context

3282 (ADR-0196) gave `Sprite` and `Overlay` a `SortKey` (`z`, then the
foot's `y`, then `order`), and the frame keeps its items in draw order
by it. It kept to its scope, sprites and rectangles: a `PaintedSprite`
(ADR-0078) is drawn with the default key. But a sprite atlas's sprites
(ADR-0157, `frame::atlas::sprite`) are `PaintedSprite`s, so a game that
packs its units into an atlas, as a game with many small pictures
should, can't key them by their feet: they sort as band 0, row 0, and
stand under every keyed sprite of their layer.

## Nick input

None. Nick's decision of 2026-12-01 (`docs/decisions.md`, *what 1.0 is
for*) made draw order part of 1.0; this extends it to the pictures it
left out.

## Scope

**In:**
- `PaintedSprite` gets a `sort: SortKey` (default from
  `PaintedSprite::new`, so no game changes a line), and `Item::sort`
  gives it.
- `PaintedSprite::foot` and `sorted_by_foot`, as `Sprite` has them (a
  painted picture has no `base`: the bottom row of its `dest`), and
  `with_sort`.
- `frame::atlas::sprite` keeps the key it is given or offers one: the
  smallest change that lets a game key an atlas sprite.
- Its snapshot line ends with ` sort=z,y,order` when it isn't the
  default, as a sprite's does.
- Two of the render card's sorted sprites (`raster::card`, `sorted`) are
  atlas sprites, so the window is held to the raster for them.

**Out (do not do):**
- anything 3282 left out: cameras (1120), sorting across layers or of
  gizmos.

**Estimated size:** about 200 lines (code 60, tests 100, docs 40).

## Implementation steps

1. The field, its constructor default, `Item::sort`, the helpers.
2. The snapshot line.
3. The atlas sprite and the render card.
4. The book's *What is drawn in front* (`frame-and-skins.md`) and the
   `shuyi-screen` skill name painted pictures and atlas sprites.

## Acceptance criteria

- [ ] An atlas sprite keyed by its foot is drawn in front of a sprite
      higher on screen in its layer, added in either order: a unit test.
- [ ] A frame whose painted pictures keep the default key draws as
      before: no checked-in snapshot changes but the render card's.
- [ ] No break of the public API: CI's `api` job finds none.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the foot, the default key, an atlas sprite sorted among sprites.
- Snapshot: the render card.

## Completion notes
