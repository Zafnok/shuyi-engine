---
id: "3901"
title: "Before the first release, shuyi-ui's growable types are under ADR-0039: its `open` types moved or argued"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3556"]
nick_input: none
completed:
---

# 3901 — Before the first release, shuyi-ui's growable types are under ADR-0039: its `open` types moved or argued

## Context

3556 (done) did ADR-0195's first part: the constructor check reads
`Result<Self, _>`, `Option<Self>` and `private` types, the deprecated
aliases are gone, and the errors, outputs, events and problems and the
contract's answers moved under ADR-0039. It split the rest one crate a
ticket, as its **Split** said, at 1,500 counted lines: this ticket is
`shuyi-ui`'s.

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
(amending ADR-0039's *When*): before a crate's first release, every
exhaustive public struct and enum is either **moved** under ADR-0039
(`#[non_exhaustive]` and a constructor that takes no two neighbouring
numbers, ADR-0151; or private fields with `#[must_use]` setters, kind 8)
or **argued** (`plain`, `closed` or `private` in `tools/exhaustive.ron`,
with a `//` comment above its line saying why it can't grow, in words a
reader can check). Nick's decision of 2026-11-14 (*no run of breaking
versions after the MVP*, quoted in 2005's Context) is why: each type
that ships exhaustive and grows later is a major version.

**The open types**, as `tools/exhaustive.ron` lists them under `open`
when 3556 merged: 125 paths, 75 names:

`ActionsView`, `AnswerView`, `AudioConfig`, `BoxStyle`, `Camera`,
`CameraLayout`, `Cards`, `ChoicesView`, `Colors`, `Cursor`, `CursorInk`,
`CursorLook`, `CursorStyle`, `DebugMenuView`, `DotStage`, `EngineColor`,
`FlashLook`, `GameHooks`, `GizmoItem`, `GlyphStyle`, `GroupView`, `Home`,
`KeyBindingsView`, `KeyCapView`, `KeyRole`, `Kit`, `LayoutPickerView`,
`LayoutView`, `LegendKeys`, `LegendRow`, `Lobby`, `MapPicture`,
`MenuItem`, `MenuItemView`, `MenuSound`, `Moment`, `NameRules`,
`OptionRow`, `OptionsView`, `Phase`, `Picker`, `Piece`, `PlasmaStage`,
`Portrait`, `Prefs`, `Profile`, `ProfileAction`, `ProfilesView`,
`Question`, `RangeLayer`, `RangeLook`, `RenderCard`, `RestoreView`,
`RowAction`, `RowGroup`, `RowView`, `ScaleMode`, `SceneCameraView`,
`ScreenHook`, `Scroll`, `Shade`, `SlotView`, `SuffixKind`, `SwitchView`,
`Talk`, `TextAsk`, `TextSpeed`, `ThreatLook`, `ThreatView`, `TileView`,
`Transition`, `ValueView`, `View`, `Walk`, `WalkSpeeds`.

Read the list again from the file when you start: a PR that grew a type
in between moved it already.

**What the sessions said** (3556's coordination, 2026-12-03):

- The game builds `MenuItemView { label, suffix, note, enabled, focused }`
  by literal (its `crates/ui/src/frames/tests.rs`, and
  `crates/ui/src/screens/battle/playdate/tests.rs`'s `item()`), and
  copies `Sprite` and `Overlay` values.
- `tools/outside-module/` (3518, #804) builds `GameHooks { debug:
  Some(ScreenHook { name, open }), .. }`: moving either changes its probe
  (`probe-game/src/lib.rs`); run its command
  (`tools/outside-module/README.md`).
- 3286 (#811, ticket only) adds `TileView::light`. **Either order with
  3286:** if 3286 is done, `TileView` has already moved under ADR-0039
  (leave it out); if not, move it here (a view a skin reads, ADR-0039
  kind 3), and 3286 adds `light` as an additive field. The game's literal
  (`crates/ui/src/map_view/glyph/tests.rs`) and destructure
  (`crates/ui/src/map_view/sprite.rs`) are the `find`s of whichever moves
  it.

**The focused row's hook returns nothing** (the retro of PRs
#720–#830, 2026-12-04, reading #821). 3288 gave `GameData::focus_row`
and `Ctx::focus_row` a `bool`, "whether it painted anything"
(`crates/ui/src/ctx.rs:254`, `:625`). Nothing reads it: every engine
skin drops it (`ctx.rs:644` in `focus_bar`, `widgets/menu/glyph.rs:97`,
`widgets/ask/glyph.rs:88`, `widgets/name_entry/glyph.rs:110`,
`screens/layout_picker/glyph.rs:165`, `screens/key_bindings/glyph.rs:453`
and `:528`, `screens/profiles/glyph.rs:142`). The engine paints its bar
before it asks, so the answer can't change what it paints. A return
value with no meaning is a contract the first release would have to
keep. The game, pinned at `81ff016f` (before 3288's `b0db3e26`), doesn't
implement the hook yet: `gh search code --repo
ibasho-corp/visions-of-shuyi 'focus_row'` finds its own
`frames::cursor::focus_row(..) -> bool` (`crates/ui/src/frames/cursor.rs:71`),
whose caller drops the `bool` too (`crates/ui/src/frames.rs:214`).
game#1453 adopts the engine's hook.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- Every `open` type of `shuyi-ui`, at each of its paths, moved or argued
  (ADR-0195), the errors and the answers first if any are left.
- Each constructor added follows ADR-0151, and each name is US-spelled
  (ADR-0170, `cargo xtask api-text --check`).
- `GameData::focus_row` and `Ctx::focus_row` return `()`, and their
  rustdoc (and `Ctx::focus_row`'s doc example) loses "returns whether it
  painted anything". `crate::toy`'s hook follows: its `FocusRowHook`
  type (`toy.rs:524`), the default `|_, _, _| false` (`toy.rs:771`) and
  `marked_focus` (`toy.rs:537`). This breaks the API: a `Breaking:` line
  with a `migration` block whose `before` is the hook with `-> bool` and
  whose `after` has no return type, and whose `find` is
  `FocusRow) -> bool` (in `before`, not in `after`), the signature the
  game's adoption (game#1453) writes if it lands first. `Ctx::focus_row`
  gets a `Breaking:` line and a `migration` block of its own, for a
  caller that reads the `bool`. At the game's pin `81ff016f`, which is
  older than 3288's `b0db3e26`, no game code calls `Ctx::focus_row`
  (`gh search code --repo ibasho-corp/visions-of-shuyi 'focus_row'`
  finds only the game's own `frames::cursor::focus_row`). Search again
  at the pin the PR sees. If no call reads the `bool`, the block's
  `what` says so and it has no `find`. If one does, `before` is that
  call (`let painted = ctx.focus_row(buf, &row);`), `after` is the
  plain call, and `find` holds the text that reads it (such as
  `= ctx.focus_row(` or `if ctx.focus_row(`).
- The book's chapter on public types and `skills/`' text on building
  engine types, where they show a type built by literal that now has a
  constructor (the `document` skill).

**Out (do not do):**

- The engine's own `_` arms beyond what the build needs: 2097.
- Splitting `shuyi-cli` into a contract crate: 3517.
- Traits (ADR-0039 kind 7) and struct-like enum variants (kind 6's last
  sentence).
- Pruning duplicate re-export paths: each path is moved or argued as it
  is.

**Estimated size:** about 2,400 lines (code 1,200, tests 700, data 300, docs 200), counted from the steps and doubled: about 50 types moved at about 20 lines each, the rest argued at a line or two.

**Split:** past 1,500 lines, finish the module in progress and open the PR; split the modules not yet done into a new ticket, `blocked_by` this one, milestone MVP, added to 2005's `blocked_by`.

## Implementation steps

1. For each name, at each of its paths: grep `tickets/open`
   (`grep -rnw '<Name>' tickets/open`): a ticket that adds a field or a
   variant now adds it to a `#[non_exhaustive]` type, and needs no change.
2. Decide moved or argued, by ADR-0039's kinds: a view, a config, an
   input, a report or a kind of thing grows; a value whose fields are its
   whole meaning, or a closed set, may be argued. Argue a type only with a
   reason a reader can check.
3. A moved type: `#[non_exhaustive]`, and a constructor when another crate,
   a template, an example, a snippet, a skill or a game builds it (ADR-0039
   kinds 2 to 4; ADR-0151 for its arguments, which `cargo xtask api`
   checks against `tools/constructors.ron`). Fix each literal and each
   exhaustive match in other crates, `templates/`, `examples/`,
   `site/snippets` and `skills/`, adding only the `_` arms the build needs
   (2097 checks the engine's own arms after the MVP).
4. Take each moved path out of the crate's `open` list, and move each
   argued one to its kind with its comment. At the end the crate's
   `open` list is gone.
5. `GameData::focus_row` and `Ctx::focus_row` (`crates/ui/src/ctx.rs`)
   return `()`; fix each engine caller and `crate::toy`'s hook. Drop the
   assertions on the returned `bool`, which no longer exists:
   `crates/ui/src/ctx/tests.rs:961` (`assert!(!c.focus_row(..))`) and
   `Ctx::focus_row`'s doc example (`ctx.rs:623`).
6. Write a `Breaking:` line and a `migration` block for every break of
   the public API a moved type makes, whether or not the game uses it
   today (one line per crate where one sentence covers them, as
   `tickets/README.md` allows). Then search the game at the pin the PR
   sees (`gh search code --repo ibasho-corp/visions-of-shuyi '<Name>'`,
   or a checkout's `git grep` at `origin/main`): each literal, each
   struct pattern without `..` (in a `let`, or an arm of a match that has
   a `_` arm too), and each match of a moved enum without a `_` arm, it
   writes is a `find` of its block. Code that still compiles after the
   move (a value built by a function, a pattern with `..`) is none.

## Acceptance criteria

- [ ] `shuyi-ui` has no `open` list in `tools/exhaustive.ron`.
- [ ] Each type that left `open` for `plain`, `closed` or `private` has a
      `//` comment above its line saying why.
- [ ] Each moved type a game builds has a unit test building it through
      its constructor (so its mutants die).
- [ ] `GameData::focus_row` and `Ctx::focus_row` return `()`. Only the
      assertions on the returned `bool` go (`ctx/tests.rs:961`, the doc
      example at `ctx.rs:623`). Every check of what the hook paints stays
      as it is: the default paints nothing (`buf.items()` stays empty),
      and each box's `marked_rows` and `marked_text` tests.
- [ ] Completion notes: a `Breaking:` line with a `migration` block for
      each break a moved type makes, the game's literals and matches as
      its `find`s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one test per moved type that a game builds, building it through
  its constructor.
- Integration: `crates/ui/tests/it/growing_types.rs` (or the crate's own
  `tests/`) gains a case for a moved enum a game matches, with its `_`
  arm.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
