---
id: "3273"
title: "A grid's terrains as two tables: their names for the `.map` legend in the rules, their glyphs and colours for the skin"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3273 — Terrain names and looks as tables

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
Every grid game writes the same three things for its terrains:

- in its rules, `TERRAIN_NAMES: [&str; N]` and `terrain_named(name) ->
  Option<TerrainId>`, the lookup `MapText::new` and `grid_map::parse`
  take for a `.map` legend;
- in its stage, `TERRAIN_LOOKS: [([char; 2], &str, &str); N]`, a unit
  struct `Terrain` and `impl Terrains for Terrain`
  (`crates/ui/src/grid/skin.rs`, line 120), indexing both arrays by
  `TerrainId`.

Snake writes 20 code lines of it (`examples/snake/src/rules.rs` and
`screens.rs`), the tutorial's last step 21
(`site/tutorial/10-ship/crates/game/src/level.rs` and `board.rs`), and
the grid template's part writes it too
(`templates/shuyi-default/stages/top-down-grid/crates/rules/src/lib.rs`
and its stage). Only the names and the looks are the game's.

The names live in the rules (pure; a `.map` is read there) and the looks
in the game's skin (ADR-0002 §4): two tables, not one.

## Nick input

None.

## Scope

**In:**
- `TerrainNames` (in the crate that has `TerrainId` and `grid_map`, so a
  rules crate can use it): `pub const NAMES: TerrainNames =
  TerrainNames::new(&["floor", "wall"]);` with `named(&self, &str) ->
  Option<TerrainId>` and `name(&self, TerrainId) -> Option<&str>`,
  `Copy`, so `MapText::new(FORMAT, move |n| NAMES.named(n))` reads.
- `TerrainLooks` in `crates/ui/src/grid/`: the names and, by
  `TerrainId`, each terrain's two glyphs and colours' names;
  `impl Terrains for TerrainLooks`. Built in a `const`.
- Both public types follow ADR-0039: say in the PR whether each is
  `#[non_exhaustive]` with a constructor (ADR-0151), or listed in
  `tools/exhaustive.ron`.
- `examples/snake`, the tutorial's last step and the grid template's part
  moved onto them; `cargo xtask template-lines` shows each shorter.

**Out (do not do):**
- The arcade part (2787): see the clause below.
- Sprite looks of terrain (the sprite skin's own table).

**Either order with 2787:** if 2787 is done, move its arcade part's
terrains onto the two tables too; if not, nothing to do (2787 writes its
part over what the engine has then).

## Implementation steps

1. Write `TerrainNames` with its tests and a doc example.
2. Write `TerrainLooks` with its tests (the glyph skin paints a map the
   same through it as through a hand-written `Terrains`: a snapshot).
3. Move the three games onto them; the book's chapters that show
   `terrain_named` or `impl Terrains` follow.

## Acceptance criteria

- [ ] No `fn terrain_named` and no `impl Terrains` left in
      `examples/snake`, `site/tutorial/10-ship` or the grid template part.
- [ ] Their snapshots and golden tables pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `named` and `name` round-trip; an unknown name is `None`.
- Snapshot: a map painted through `TerrainLooks` matches the hand-written
  `Terrains`'s picture.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
