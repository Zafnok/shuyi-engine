---
id: "3287"
title: "A backdrop shown at half size: a second frame inside a window of the frame, its cells, glyphs and sprites all drawn smaller than 1:1"
type: feature
milestone: After MVP
tier: 0
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3287 — A backdrop shown at half size

## Context

1. **The game ticket:** game#1459
   ([`tickets/open/1459-guide-pictures-frame-what-the-topic-is-about-in-every-box.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1459-guide-pictures-frame-what-the-topic-is-about-in-every-box.md),
   done in its PR) and its follow-up game#1461, which uses this ticket.
   The game's tutorial shows, beside a tip's text, a short loop of the
   real game: a second game, staged, whose frame is cut down to a small
   window of the tip's box. Some of what a tip is about (a forecast
   panel, a fight, a question box) is wider than that window, so today
   it is cut. The owner approved this engine ticket on 2026-12-03.
2. **The job:** show a whole frame of a second game (or any glyph frame
   a screen builds) inside a window of the frame at half its size, so
   a part bigger than the window still shows whole.
3. **No friction review:** a missing feature. The game ships a 1:1
   workaround meanwhile (regions picked to fit, marked
   `// engine-friction: engine#3287`).
4. **The generic shape:** a [`Backdrop`] that draws its scene *smaller*
   than the console: each scene pixel half a console pixel, cells,
   glyphs, rectangles and sprites alike. Today `GlyphBuffer::set_backdrop`
   takes a whole zoom 1 to 4 (`MAX_ZOOM`,
   `crates/ui/src/frame/glyph_buffer/backdrop.rs`), so a scene can only
   be drawn at its size or bigger. `GlyphBuffer::blit` copies another
   buffer at 1:1 only, and says both buffers have cells of the same size.
   Nothing else places a buffer smaller (`cargo shuyi docs "draw a buffer
   scaled"`, `"blit"`, `"painted picture"` at the game's pin `81ff016`:
   only the backdrop and painted pictures, which are pixels a skin makes,
   not cells and sprites).
5. **Another game that would write it:** a platformer's pause screen
   with a picture-in-picture of the level around the player; a farming
   game's shop window showing a small live preview of the field a
   sprinkler would water; a strategy game's replay thumbnails on its
   load screen. Each draws a frame its own code builds, smaller, in a
   window.

The game today: `gh search code --repo ibasho-corp/visions-of-shuyi
set_backdrop` finds `crates/ui/src/harness.rs` (copying a backdrop
whole) and the title screen's tests; no screen of the battle uses a
backdrop, so the tip box can take the frame's one backdrop.

Related: 1120 (cameras with a whole zoom 1–4) and 3236 (parked
research: smooth, fractional zoom) are about a world drawn bigger or
smoothly. This ticket is one fixed reduction, nearest-pixel, of a
backdrop; it plans none of their types. Either order with 1120: if 1120
is done first, its camera zoom keeps its whole steps and this ticket
adds the half step to the backdrop only; if not, nothing to do (1120
reads the backdrop's zoom as it finds it).

## Nick input

None.

## Scope

**In:**
- A backdrop's size as a scale, not only a whole zoom: a public
  `BackdropScale` (`#[non_exhaustive]` enum: `Times(u8)` for today's
  1–4, `Half`), `GlyphBuffer::set_backdrop_scaled(scene, clip,
  origin_px, scale)`, and `Backdrop::scale()`. `set_backdrop(…, zoom)`
  stays as it is (it is `set_backdrop_scaled(…, Times(zoom))`), and
  `Backdrop::zoom()` keeps answering the whole zoom (1 at `Half`, as
  the nearest whole step; its docs say so). Additive: no API break.
- `Backdrop::scene_offset(scale)` for `Half`: the origin times half a
  window pixel per scene pixel, rounded to whole window pixels as today.
- Every renderer draws `Half`: the software raster
  (`crates/ui/src/frame/raster.rs`, `draw_backdrop`) draws the window
  at 1 scene pixel per window pixel into a scratch image twice the size
  and keeps every second pixel of every second row (nearest, no
  smoothing: what `frame-png`, snapshots and the web's software path
  show); the window (`crates/app/src/render.rs`, `draw_backdrop`) draws
  with `scene_scale = 0.5 × scale`, nearest filtering, and the same
  pixels as the raster at scale 2 and up; the one-bit renderer
  (`crates/ui/src/frame/onebit.rs`) as the raster does, its dirty
  rectangles unchanged.
- The snapshot text (`crates/ui/src/frame/snapshot.rs`) names the
  scale (`half`), as it names the zoom.
- The book's frame chapter (`site/content/learn/book/frame-and-skins.md`)
  and the `shuyi-screen` skill: a frame of another game shown small, in
  a window, with a backdrop at `Half`.

**Out (do not do):**
- Other fractions (a third, three quarters), smooth (filtered)
  drawing: 3236's research.
- More than one backdrop a frame, or a backdrop inside a backdrop's
  scene (its own still isn't drawn).
- Cameras, world layers: 1120.
- The game's use of it (see-through cells in the tip box, the scaled
  frame, the rule for when to halve): game#1461.

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

## Implementation steps

1. `BackdropScale` and `set_backdrop_scaled` in
   `crates/ui/src/frame/glyph_buffer/backdrop.rs` and
   `glyph_buffer.rs`; `Backdrop::new` takes the scale; `zoom()` from it;
   `scene_offset` for `Half`. Re-export beside `Backdrop`.
2. The raster's `draw_backdrop`: `Half` draws into a window image of
   twice the size at `scene_px = s`, then reduces it 2:1 by taking the
   top-left pixel of each 2 × 2 block.
3. The app's `draw_backdrop`: `scene_scale` from the scale (0.5 ×
   `fit.scale` at `Half`).
4. The one-bit renderer: the same reduction as the raster.
5. The snapshot's line for a backdrop names `half`.
6. The book and the skill; `cargo xtask api` lists the additions.

## Acceptance criteria

- [ ] A backdrop at `Half` of a scene twice the window's size shows the
      whole scene in the window: its four corner cells' colours at the
      window's four corners (raster, at scales 1, 2 and 3).
- [ ] A sprite of the scene at `Half` is drawn at half its size, at
      half its position, clipped to the window.
- [ ] `set_backdrop` and a backdrop at `Times(z)` draw exactly as
      before: the raster's existing backdrop tests and snapshots pass
      unchanged.
- [ ] The window renderer and the raster agree on a `Half` backdrop's
      pixels at scale 2 (the capture test the backdrop has, or a new
      one beside it).
- [ ] `Backdrop::zoom()` is 1 at `Half`; `scale()` is `Half`.
- [ ] No API break: CI's `api` job shows additions only.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `scene_offset` at `Half`; `zoom()` and `scale()`;
  `set_backdrop` equals `set_backdrop_scaled(…, Times(z))`.
- Property: for any scene, window and origin `(ox, oy)` of even whole
  scene pixels (the scene pixel at the window's top-left), a `Half`
  backdrop's raster at scale 1 shows at window pixel (x, y) what the
  same scene at `Times(1)` shows at window pixel (2x, 2y) of a window
  twice the size, from the same origin: the reduction keeps every
  second pixel of the 1:1 drawing, glyphs that draw past the scene's
  edge included, so the clear colour shows exactly where it shows at
  1:1. An odd origin is placed as `scene_offset` rounds it (half a
  window pixel, rounded away from zero, as today's rounding does);
  its unit test pins that, and the property doesn't cover it.
- Snapshot / integration: a raster picture of a glyph frame with a
  sprite shown at `Half` in a window of another frame.

## Progress

- Steps 1–5 done: `BackdropScale`, `set_backdrop_scaled`, raster's 2:1
  reduction, the window draws half via a nearest target and an opaque
  material (matches the raster at scales 1, 2, 3 locally), the one-bit
  renderers draw half at 1:1 until 3290, the snapshot line says `half`,
  the half render card. Next: step 6 (book, skill, api), gates.

## Completion notes

*(Filled in by the session that completes the ticket. Name the game PR
that moves the pin, game#1461's.)*
