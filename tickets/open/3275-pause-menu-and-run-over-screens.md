---
id: "3275"
title: "Ready-made overlays: a pause menu (Resume, back to the title) and a run's end (how it ended, Again, the title), opened on focus loss by the engine"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3275 — A ready-made pause menu and a run's end

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
`examples/snake/src/screens.rs` writes two overlays most small games write
in the same shape, 127 code lines with their helpers:

- `Pause` with `PAUSE_ITEMS` (57): over the stage, "Paused", Resume or
  back to the title, Up and Down between them, Confirm to choose, Cancel
  to resume, its help line; it pops with a choice the stage reads in
  `uncovered`.
- `Over` (53): over the stage, a title saying how the run ended, a line
  with the score, Confirm to play again, Cancel for the title.
- `dialog` (11), the box both draw in, and `Then` (6), the choice they
  pop with.

And `lib.rs`'s `ON_SYSTEM` (5) pushes the pause menu when the window
loses focus during a run (3245's hook). A platformer, a shooter, a puzzle
with a timer, a brick breaker (2738), a maze chase (2776) all write these.
The engine has a `Menu` widget (`crates/ui/src/widgets/menu.rs`) and ready
screens of rows a game gives (`crates/ui/src/screens/`: options, key
bindings, profiles), but no pause menu and no end of a run.

## Nick input

None.

## Scope

**In:**
- In `crates/ui/src/screens/`, two overlays generic over the game's
  `GameData`, each a plain-data view and a glyph painting (as the other
  ready screens are), and with pointer input as the `Menu` widget has:
  - `PauseMenu`: a title and two items (Resume, back to the title) on
    the `Menu` widget; it pops with `RunChoice::Resume` or
    `RunChoice::Title`; Cancel resumes.
  - `RunOver`: a title text and lines the game gives (snake: `over.died`
    or `over.filled`, and its score line), Confirm pops with
    `RunChoice::Again`, Cancel with `RunChoice::Title`.
  - `RunChoice { Resume, Again, Title }`, read with
    `ScreenResult::take::<RunChoice>()` as `Then` is today.
- Their text keys are the engine's (`pause.title`, `pause.resume`,
  `pause.quit`, `pause.help`, `over.help`), the help lines naming the keys
  through the keymap (`AGENTS.md` rule 8).
- A system hook for the short path that opens the pause menu over a
  named screen on `SystemEvent::FocusLost` (`BasicGame::pause_on_focus_lost
  ("stage")` or a `SystemHook` the engine gives), replacing snake's
  `ON_SYSTEM`.
- `examples/snake` moved onto them: `Pause`, `PAUSE_ITEMS`, `dialog`,
  `Then`, `Over` and `ON_SYSTEM` go; its screen snapshots
  (`tests/it/snapshots/it__screens__*.snap`) may change only in the
  overlays' layout, which the PR shows.
- Public types per ADR-0039 and ADR-0151.

**Either order with 2351:** if 2351 is done, the overlays' English goes
in the engine's own `crates/ui/lang/en/ui.ron`, beneath the game's; if
not, the `blank` template's `files/en.ron` and snake's gain the keys, and
2351 moves them with the engine's other keys.

**Out (do not do):**
- A pause that keeps the screen below running (2367, parked).
- A high-score table (3054, parked).

**Estimated size:** about 900 lines (code 400, tests 300, docs 200).

## Implementation steps

1. `RunChoice`, `PauseMenu` with its view, painting and tests.
2. `RunOver` with its view, painting and tests.
3. The focus-loss hook, with a Harness test (a `FocusLost` over the named
   screen pushes the menu; over another screen, nothing).
4. Move snake onto them; its playthrough and screens tests pass.
5. The book's chapter on screens, and `skills/` where a skill writes a
   pause menu by hand (`grep -rln "pause" skills`).

## Acceptance criteria

- [ ] `examples/snake/src/screens.rs` has no `Pause`, `Over`, `dialog` or
      `Then`, and `lib.rs` no `ON_SYSTEM`.
- [ ] Each overlay has a Harness test of its choices and a snapshot.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Harness: each choice of each overlay pops with its `RunChoice`.
- Snapshot: each overlay's view and its glyph picture.
- Harness: the focus-loss hook.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
