---
id: "3280"
title: "Engine panels and the text box take the game's frame by kind, and a frame drawn at 1.5x"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3280 — Engine panels and the text box take the game's frame by kind, and a frame drawn at 1.5x

## Context

1. **The game ticket:** game#1433
   (<https://github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1433-the-engines-screens-the-dialogue-box-and-portraits-in-frames.md>),
   split from game#1381 on 2026-11-29. game#1381 frames every window the
   game paints itself; game#1433 frames the ones the engine paints, and
   waits on this ticket.
2. **The job in one sentence:** a game draws the options screen, the key
   bindings, the profiles screen, the layout picker, the dialogue text box
   (with its speaker's name on a plate) and the question box in picture
   frames of its own, a different picture for some of them, and draws one
   picture frame at one and a half times its pixels.
3. **No friction review:** a missing feature. It is the part of 2338
   that 3249 left ("every engine panel and text box asking for it"),
   carved out because the game needs it now, plus a zoom 2338 doesn't
   plan.
4. **The generic shape:**
   - Every engine skin that draws a box builds a `PanelLook` and draws
     it with `GlyphBuffer::panel` (its frame and title plate come with
     it, 3249). The options screen (`screens/options/glyph.rs`, `paint`),
     the key bindings (`screens/key_bindings/glyph.rs`, `paint` and the
     box at line 523), the layout picker (`screens/layout_picker/glyph.rs`,
     `paint_panel`) and the menu widget's `paint` build their look
     themselves; the text box (`dialogue/text_box/glyph.rs`,
     `paint_frame`), the question widget (`widgets/ask/glyph.rs`,
     `paint`), the name boxes (`widgets/name_entry/glyph.rs`, `paint_box`)
     and the profiles screen (`screens/profiles/glyph.rs`, `paint` and
     `paint_actions`) call `draw_box` (checked at engine `4a7b556`, the
     game's pin). None can take a caller's frame, so a game's picture
     look stops at the engine's screens.
   - A game decides each box's look: a hook on `GameData` that takes
     which engine box it is (a kind) and the look the skin built, and
     gives back the look to draw. The default gives it back unchanged, so
     every game that sets nothing draws exactly as today.
   - `NineSlice::zoom` is whole console pixels per picture pixel
     (`scale()`, `u32`). A frame drawn at 1.5x has corners 1.5 times
     their picture's size at a window scale of 2: a 34-pixel border is
     51 console pixels there (102 screen pixels); the size at other
     scales is in Scope (3 screen pixels per picture pixel).
5. **An example from a game that isn't tactics:** a farming game's
   options and its shopkeeper's text box in wooden frames, the text box's
   speaker on a brass plate, and the character portraits beside it in a
   larger ornate frame drawn at 1.5x so its carving reads at the size of
   the font.

## Nick input

None.

## Scope

**In:**
- **A panel kind:** `shuyi_ui::frame::draw::PanelKind`, `#[non_exhaustive]`
  (ADR-0039): `Options`, `KeyBindings`, `LayoutPicker`, `Profiles`,
  `TextBox`, `Question`, `NameEntry`, `Menu`. Its doc names the skin that
  draws each.
- **The hook:** `GameData::panel_look(ctx, kind: PanelKind, look:
  PanelLook) -> PanelLook` (or the shape the engine's `GameData` hooks
  use), default `look`; `Ctx::panel_look(kind, look)` calls it.
- **Every engine box asks:** the skins in Context item 4 pass their look
  through the hook before drawing. The ones that call `draw_box` today
  draw through `GlyphBuffer::panel` instead, with the same lines and
  colours when the hook changes nothing (their snapshots unchanged). The
  text box puts its speaker's name in the panel's title, so a game's
  `TitlePlate` sits behind it. The menu widget's `paint` passes
  `Menu`; `paint_with` keeps a caller's look as it is.
- **A frame at 1.5x, on whole screen pixels.** One rule decides the
  size: every picture pixel of the frame is drawn as the same whole
  number of screen pixels `n`, the nearest to 1.5 times the window
  scale, a tie rounding down, and never less than 1: `n` is 1 at scale
  1 (the font's pixel), 3 at scale 2, 4 at scale 3 (4.5 rounds down), 6
  at scale 4. The frame is `n / scale` times its picture: exactly 1.5 at
  even scales (2, 4, …), 1 at scale 1 and 4/3 at scale 3. So a border of `b`
  picture pixels is `b × n` screen pixels at every scale (a 34-pixel
  border: 34 at scale 1, 102 at scale 2, 136 at scale 3), and no column
  of the picture is wider than another.
- **Where that is decided:** console pixels can't hold `b × n / scale`
  at every scale (34 × 4 / 3 isn't whole), so the corners' and edges'
  sizes are worked out in screen pixels where the scale is known: the
  backend (`shuyi-app`'s `draw_sprite` or a frame pass before it), and
  `frame-png` and the one-bit renderer the same way. A zoom in
  `NineSlice` says "1.5x" (a half-step zoom, a ratio, or the shape the
  review picks; additive under ADR-0039); `nine_slice_sprites` still
  lays the parts in console pixels for the frame's place, with the
  rule above in its doc for how big a part is drawn.
- **No remainder:** only the corners and the edges' thickness are whole
  picture pixels times `n`. The edges' length and the middle fill what
  the corners leave, stretched or tiled as `EdgeFill` and `CenterFill`
  say, a cut last tile clipped as today, so the frame always meets the
  panel's outer edge (its outset) exactly.
- **A panel narrower (or shorter) than its two corners:** the corners
  are cut on their inner side as `nine_slice_sprites` cuts them today
  (`kept`: the low corner keeps `min(its size, max(len − high, (len +
  1) / 2))`, the high one the rest), at their `n`-pixel size, with no
  edge or middle between them. Each corner stays anchored at its own
  outer corner, so the frame still meets the outer edge exactly; a
  corner never overlaps the other or reaches past the panel.
- The toy game (`examples/` or the test `ToyCtx`) frames one engine
  panel through the hook, so the engine's tests show it.
- A short ADR note, or an addition to ADR-0163: engine boxes ask the
  game for their look by kind.

**Out (do not do):**
- 2338's tiled pictures (`tiled_sprites`), `src_rect`'s move and the
  menu's note rule: 2338 keeps them. **Either order with 2338:** if 2338
  is done first, keep its `GameData::nine_slice` and `Ctx::panel_frame`
  for the frame, and add the kind and the `GameData::panel_look` hook
  (a `PanelFrame` can't set `PanelLook::plate`, so the text box's
  speaker plate needs the look-level hook either way); if not, 2338
  builds on this ticket's hook instead of a second one.
- Any picture, frame data or the game's frame names: the game's.
- A frame for the map, the cursor or gauges.

**Estimated size:** about 700 lines (code 350, tests 300, docs 50).

**API:** additive only (a new enum, a defaulted `GameData` method, a
`NineSlice` constructor or field under `#[non_exhaustive]`). If the
review finds a break, each gets a `Breaking:` line in the completion
notes. The game's PR that moves the pin (game#1433) follows this one.

## Implementation steps

1. `PanelKind` and the `GameData`/`Ctx` hook, default identity, with
   their docs.
2. The options, key bindings and layout picker skins pass their looks
   through it.
3. The text box, the question widget, the name boxes and the profiles
   screen draw their boxes with `GlyphBuffer::panel` and a look through
   the hook; the speaker's name becomes the text box's panel title.
4. The menu widget's `paint` asks with `Menu`.
5. The 1.5x zoom on `NineSlice` and in `nine_slice_sprites`; the
   backend's whole-screen-pixel rule for a sprite drawn at 1.5 times its
   picture.
6. The toy's framed panel, the ADR note, the book's page on frames.

## Acceptance criteria

- [ ] With no hook set, every engine screen's and widget's snapshot is
      unchanged.
- [ ] A test game's hook frames the options screen, the key bindings, the
      layout picker, the profiles screen, the text box (its speaker on the
      title plate), the question widget and the name boxes, each told
      apart by its kind (a test per kind reads the buffer's sprites).
- [ ] A 1.5x frame's 34-pixel border is 34 screen pixels at scale 1,
      102 at scale 2 (51 console pixels) and 136 at scale 3; every
      picture pixel is drawn the same whole width at each scale (a
      backend test at scales 1, 2, 3 and 4).
- [ ] A 1.5x frame meets its panel's outer edge exactly at every scale:
      the edges and the middle take what the corners leave, and on a
      panel narrower than its corners the corners are cut on their
      inner side with nothing between them (a test, one cell wide too).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the hook's default; each kind reaching the hook; `n` for
  scales 1 to 4; the 1.5x corners and edges.
- Snapshot / integration: every engine screen's and widget's snapshot
  unchanged with no hook; the framed toy panel; the backend's
  screen-pixel widths at scales 1, 2 and 3.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
