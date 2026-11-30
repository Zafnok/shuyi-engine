---
id: "3463"
title: "The eval's checks exercise each task's rules, not only its first frame"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3463 — The eval's checks exercise each task's rules, not only its first frame

## Context

The retro of PRs #489–#680 (2026-11-28) found that the eval's `Scene`
checks mostly read a game's opening position. A game that draws the
right board and reports the right keys but plays no rule passes them.
2525 will score real agents on these checks, so a weak check scores a
broken game as a working one.

- **`evals/tasks/box-pushing.ron`** has one `Scene` check: level 1,
  untouched, `/moves` `0` and `/won` `false`. No check makes a move, a
  push, a win or an undo. The prompt can't ask for more today, because
  it never says what level 1 looks like, so a check can't know which way
  to walk.
- **`evals/tasks/tic-tac-toe.ron`** has two: X's first mark, and one won
  game for X. No draw, no win for O, and no mark refused on a taken
  cell. The prompt doesn't say that a mark on a taken cell is refused.
- **`evals/tasks/snake.ron`** checks a fresh game (`/length` `3`,
  `/score` `0`) and a crash into a wall. Nothing checks eating or
  growing. The food lands on a random free cell (`place_food`,
  `examples/snake/src/rules.rs:354`), so a check can't steer to it.
- **The negative control** (`.github/workflows/ci.yml`, the `eval` job,
  lines 963–985) grades box-pushing's and tic-tac-toe's plain templates
  with `--template-only` and needs `Check` to pass and every `Scene` to
  fail. Snake has no such step.

The checks read only the contract and what the prompt names
(`evals/README.md`, *A task*). So each new check needs a fact the prompt
states, and the reference must play it. What the references do today
(checked 2026-11-28):

- box-pushing's reference (`site/tutorial/10-ship`) has level 1 as a
  room 5 cells wide and 3 tall inside its walls
  (`crates/game/files/levels/1.map`). The player starts on the middle
  row's second cell, one box is right of the player, and the one target
  is two cells right of the box. Its `scene` gives `moves` as the
  history's length, and a refused move isn't counted (`Board::send`,
  `crates/game/src/board.rs:222`). Its test already plays `Right Right`
  to a win (`crates/game/tests/tools.rs:61`);
- snake's reference (`examples/snake`) moves every 8 steps at the start
  (`files/tuning.ron`, `first_period: 8`: 7.5 cells a second), heading
  right from `(6, 7)` on a 25 × 14 board, 17 cells from the wall ahead.

## Nick input

None.

## Scope

**In:**

- **box-pushing.** The prompt adds what level 1 is ("a room 5 cells wide
  and 3 tall inside its walls; the player starts on the middle row's
  second cell, one box is right of the player, and the level's one
  target is two cells right of the box") and that a move into a wall,
  or a push of a box into a wall or another box, changes nothing and
  isn't counted. New `Scene` checks, each from the title (`Confirm`,
  `Confirm`, then):
  - `Right`: `/moves` `1`, `/won` `false`;
  - `Right`, `Undo`: `/moves` `0`;
  - `Up`, `Up`: `/moves` `1` (the second runs into the wall);
  - `Right`, `Right`: `/moves` `2`, `/won` `true`.
- **tic-tac-toe.** The prompt adds that a mark on a taken cell changes
  nothing: the same player is still to move. New `Scene` checks, the
  cells written here and their `Act` steps worked out from the
  prompt's cursor rules (it starts on the middle and stays after a
  mark):
  - a taken cell: X marks the middle, then `Confirm` again: `/turn`
    `o`, `/winner` `""`;
  - a draw: X middle, O top-left, X top-right, O bottom-left, X
    middle-left, O middle-right, X top-middle, O bottom-middle, X
    bottom-right: `/winner` `draw`;
  - O wins: X middle, O top-left, X top-middle, O middle-left, X
    bottom-right, O bottom-left: `/winner` `o`.
- **snake.** The prompt adds that the snake moves 7.5 cells a second at
  the start (a move every 8 steps at 60 steps a second), that a game's
  first food is on the cell right ahead of its head, and that the snake
  grows by its new cell at the move after the one that eats (as
  `examples/snake`'s `advance` and `eat` do). Two new
  `Scene` checks, since the second food is random and may be right
  ahead too: `Confirm`, then a `Wait` long enough for one move and
  short of a second: `/score` `1`, `/length` `3`, `/over` `false`; and
  `Confirm`, then a `Wait` long enough for two moves and short of a
  third: `/length` `4`, `/over` `false` (no `/score`, which is 2 if the
  second food was ahead; a growth shows at the move after the eating).
  Work each `Wait` out from the prompt's speed, not from the
  reference's output.
- **examples/snake places its first food on the cell ahead of the
  head**, as the prompt now says: in `Snake::new`
  (`examples/snake/src/rules.rs:173`), with every later food drawn by
  `place_food` as now. Its rules test gains a case for it. A golden or
  snapshot that changes is blessed, and the PR says which and why.
- **The negative control for snake.** A step in the `eval` job, as
  box-pushing's and tic-tac-toe's are: `--template-only` on `snake`
  exits 1, `Check` passes and every `Scene` fails. `evals/README.md`'s
  `--template-only` sentence names the three tasks.
- **Each new check fails on the plain template.** The new checks read
  the same data keys, which the plain templates don't have, so the CI
  steps pass unchanged for box-pushing and tic-tac-toe. Run them to see
  it.
- **Behaviour for a game:** none outside `examples/snake`, whose first
  food moves to the cell ahead of the head.

**Out (do not do):**

- The platformer's task: its `reference` is `None` (1127 gives it one).
- A new check kind (a range, a comparison, steering by the scene): the
  checks stay `Scene` with equal values.
- Running a real agent on the tasks (2525): it reads the task files on
  the day it runs, so it grades the new checks with no change to 2525.
- The release's smoke test (3459): it grades with
  `evals/tasks/box-pushing.ron` as it is on the day, so nothing in 3459
  changes.
- snake's template (2787 moves it to `arcade`): the template-only step
  reads the task's `template`, so it follows 2787's change, and nothing
  in 2787 changes.
- The reference of tic-tac-toe changing its rules: if it doesn't refuse
  a taken cell or end a draw as the prompt says, fix the reference, not
  the check.

**Either order with 2572:** if 2572 is done, give
`evals/tasks/maze-chase.ron` the same kind of checks: its prompt fixes a
pellet's cell from the start, so a `Scene` check eats it and reads the
score, and add its `--template-only` step to the `eval` job; if not,
nothing to do (2572 writes its task that way).

## Implementation steps

1. Read `crates/xtask/src/eval/task.rs` (the `Scene` check and `Wait`),
   the three task files, `evals/README.md`, the `eval` job, and the
   references' `scene` functions
   (`site/tutorial/10-ship/crates/game/src/tools.rs:94`,
   `examples/snake/src/tools.rs:95`,
   `evals/references/tic-tac-toe/crates/game/src/stages/top_down_grid/tools.rs:81`).
2. Write the new prompts' lines and checks. Work each check's steps out
   from the prompt, then run `cargo xtask eval-reference <id>` and see
   every check pass. A check that fails on the reference means the
   reference breaks the prompt: fix the reference.
3. Move snake's first food, with its test.
4. Run `cargo xtask eval-reference <id> --template-only` for the three
   tasks and see every `Scene` fail; add snake's CI step.
5. `evals/README.md`; then the gates.

## Acceptance criteria

- [ ] box-pushing has the four new `Scene` checks, tic-tac-toe the
      three, snake the two, each with the values this ticket gives.
- [ ] Each prompt states every fact its new checks read: level 1's
      layout and refused moves; a refused mark on a taken cell; the
      speed and the first food.
- [ ] `cargo xtask eval-reference --all` passes.
- [ ] `--template-only` exits 1 on box-pushing, tic-tac-toe and snake,
      with `Check` passed and every `Scene` failed, in the `eval` job.
- [ ] In `examples/snake`, a new game's first food is the cell right of
      the head (a unit test), and later food is drawn as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: snake's first food.
- Integration: `eval-reference` on the three tasks, and
  `--template-only` on each (CI's `eval` job).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
