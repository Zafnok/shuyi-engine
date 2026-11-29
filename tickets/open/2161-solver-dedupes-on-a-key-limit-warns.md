---
id: "2161"
title: "The level solver dedupes on a key the game gives, and the template's check warns instead of failing when a search hits its limit"
type: feature
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2161 — The solver dedupes on a key; a limit warns

## Context

2112 (#641) built the level solver, `shuyi_core::search`
(`crates/core/src/search.rs`), and 2150 (#654) taught it in the book's
project. A retro of PRs #489–#680 (2026-11-28) found that it fails the
games it was built for.

- **It dedupes on the whole state.** `Solver::keep`
  (`search.rs`, about line 314) hashes the state with `state_hash` and
  confirms with `Eq`. The module docs admit the cost (lines 41–44): "A
  state that keeps its turn number is never equal to a state of another
  turn", so the states kept grow with the depth, and a level a piece can
  walk forever never runs out of states.
- **Every game the engine makes keeps its turn.** The grid template's
  stage does (`templates/shuyi-default/stages/top-down-grid/crates/rules/src/lib.rs`,
  `Stage::turn`), and so does the book's puzzle
  (`site/tutorial/09-test/crates/game/src/rules.rs`, its `turn` field),
  because `play` reads it for its turn limit.
- **The template's stage has luck too.** Its wanderer steps where
  `self.rng.index(..)` picks, every turn (`Stage::wander`, lines
  210–224), so its `SimRng` moves on each step, and a key without the
  turn still differs at every step: two arrivals at the same place have
  different luck to come. Leaving the luck out of a key would be wrong
  (the children differ). So a key helps the book's puzzle, which has no
  luck, and not the template's stage, whose fix is the warning.
- **So `cargo shuyi check` fails a bigger map that can be won.** The
  template's `prove_stage`
  (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs`,
  lines 85–112) turns `Solve::LimitReached` into a `ContentError` on
  `files/stage.map`, and `Tools::check` (line 230) runs it with
  `Limits::default()`. An error fails `check`, so a stage the search
  can't finish within 100 000 states fails the game's gates although
  nothing in its files is wrong.
- **The book teaches the workaround.** `LineBot::new`
  (`site/tutorial/09-test/crates/game/src/tools.rs` and
  `10-ship/…/tools.rs`, line 46) uses `Limits::DEFAULT.with_states(1_000_000)`,
  and the chapter (`site/content/learn/book/box-pusher/09-test.md`,
  lines 121–124) explains it: level 5's 30-step line takes 165 280
  states. `LineBot::new` runs the whole search on each bot it makes:
  once per playtest plan (`playtest_plan`, line 189, clones it for each
  try) and once per level in `tests/tools.rs`.
- The test skill says the same (`skills/shuyi-test/SKILL.md`, lines
  181–187: "For `Exhausted` and `LimitReached`, `check` returns a
  `ContentError`"), and so does `site/content/learn/book/testing.md`
  (line 212).

The fix has two halves. A game without luck says which part of its
state the search compares (its position without the turn), so the
search finds each place once; and a search that stops at its limit
proves nothing either way, so it is a warning, not an error.

`check`'s contract has no warnings for content today:
`crates/cli/src/contract/check.rs` builds `CheckOutput { errors, targets }`
and answers `ok` only when `errors` is empty. Only `check --target` has
warnings (its `Level::Warning`, lines 288–306).

`grep -rnw` over `tickets/open` for `Solver`, `solve`, `SearchKey`,
`LimitReached`, `prove_stage` and `LineBot`: 3009 implements `Think` for
`Solver<R, G>` and 3344 runs it on its pool. This ticket keeps the type
`Solver<R, G>` with the same parameters, so neither changes. 2113's
minimax and MCTS search other trees and dedupe nothing.

## Nick input

None.

## Scope

**In:**
- **The key**, in `shuyi_core::search`: a trait
  ```rust
  pub trait SearchKey: TurnRules {
      /// What the search compares: everything `legal_commands`, `apply`
      /// and `outcome` read, nothing they don't (a turn counter). Its
      /// maps and sets are ordered (`BTreeMap`, `BTreeSet`), as
      /// `state_hash` needs: a `HashMap` or `HashSet` can compare equal
      /// and hash differently.
      type Key: Serialize + Eq;
      fn search_key(&self) -> Self::Key;
  }
  ```
  with `Solver::keyed(start, goal, limits)` and `solve_keyed(start, goal,
  limits)` for `R: SearchKey`. `Solver` already holds its hash as a `fn`
  pointer (`hash: fn(&R) -> Result<StateHash, HashError>`); the keyed
  constructor sets it to hash `search_key()`, and a second `fn(&R, &R) ->
  bool` field compares the keys in place of `==`. So `Solver<R, G>` keeps
  its parameters, and `Solver::new` and `solve` keep today's whole-state
  dedupe.
- The module docs: the rule "A state that keeps its turn number" becomes
  "use `solve_keyed`", and a rule says the key's contract: two states
  with equal keys must have the same legal commands, children and
  outcome, so a turn limit read by `outcome` must be in the key. Breadth
  first keeps the first, shortest, arrival at each key, so the line found
  is still a shortest one.
- **A warning in `check`:**
  - `shuyi_assets::ContentError` (`#[non_exhaustive]`) gains `pub
    warning: bool`, false from every constructor, and `#[must_use] pub
    fn as_warning(self) -> Self`. Additive (ADR-0039).
  - `check` (`crates/cli/src/contract/check.rs`) splits `GameTools::check`'s
    list: the warnings go to a new `CheckOutput::warnings: Vec<Problem>`
    (`#[serde(default)]`), and `ok`, `loaded` (whether the atlas check
    runs) and the text's verdict read the errors alone. The text prints
    each warning as `warning: <file>: <message>`. The schema
    (`crates/cli/schemas/check.output.json`) is regenerated.
  - Every other reader of `GameTools::check`'s list (`grep -rn
    "\.check()" crates/cli/src`: `bench.rs`, `contract/run.rs`, the
    bake's and the export's checks) passes a list of warnings alone.
- **The grid template:** `prove_stage` keeps `solve` (its stage's luck
  is part of what the search must compare, so it gets no key), and
  `Solve::LimitReached` gives a warning on `MAP` ("the stage isn't
  proved winnable on seed 0: the search stopped at N states");
  `Exhausted` stays an error. Its doc comment (lines 85–91) says why:
  the turn and the wanderer's luck make every state new.
- A `Behaviour:` line in the completion notes: `shuyi-cli`: `check`
  answers `ok` with a warning a game's `check` marks with
  `ContentError::as_warning`; and one for the grid template: a stage
  the search can't finish is a warning.
- **The book's project:** the puzzle implements `SearchKey` without its
  turn; `LineBot::new` calls `solve_keyed` with `Limits::DEFAULT`, and
  the `with_states(1_000_000)` line and its comment go. Edit
  `09-test`'s folder, record it with `cargo xtask tutorial-steps
  --record 09`, and remake the later steps with `--write`
  ([ADR-0168](../../docs/adr/0168-the-book-projects-steps-made-from-the-first-and-a-patch-each.md)).
- The docs, in their homes (the `document` skill): the chapter
  `09-test.md` (its "Why `with_states(1_000_000)`?" paragraph becomes
  why the puzzle gives a key), `testing.md`'s solver passage,
  `skills/shuyi-test/SKILL.md` (a limit is a warning; the key),
  `docs/contract.md`'s `check` row (its `warnings`), and an ADR for the
  key hook and the warning (the `write-adr` skill).
- No new public type is left exhaustive; `SearchKey` is a trait.

**Out (do not do):**
- Keeping fewer states in memory (the search still keeps each kept
  state for its parents and the `Eq` check of the unkeyed path).
- A `check --strict` that fails on warnings.
- Warnings in the loaders' own `ContentErrors`: only a game's `check`
  makes them here.
- Slicing (3009) and the pool (3344): the type they build on keeps its
  parameters.
- Changing `Limits::DEFAULT`.

**Estimated size:** about 1,000 lines (code 400, tests 350, docs 250).

**Split:** past 1,000 lines, split off the warning in `check` (the
`ContentError` flag, `CheckOutput::warnings` and their docs) into a new
ticket, with `prove_stage` keeping its error until it lands.

## Implementation steps

1. `crates/core/src/search.rs`: `SearchKey`, the keyed constructor and
   `solve_keyed`, the second `fn` field, the module docs' rules.
2. Tests in `crates/core/src/search/tests.rs` (below).
3. `crates/assets/src/error.rs`: `warning` and `as_warning`.
4. `crates/cli/src/contract/check.rs`, `contract.rs` and the schema:
   `warnings`; the other readers of the list.
5. The grid template's `tools.rs` and its `tests/stage.rs`.
6. The book's project: `09-test`, recorded, then the steps after it
   written again.
7. The chapter, `testing.md`, the test skill, `docs/contract.md`, the
   ADR.

## Acceptance criteria

- [ ] A fixture with no luck whose state counts its turn, on an open
      map of at least 20 × 20 free cells with its goal 30 steps away:
      `solve` with `Limits::DEFAULT` answers `LimitReached`, and
      `solve_keyed` answers `Solved` with a 30-command line in at most
      as many states as the map has free cells.
- [ ] `solve_keyed`'s line is the same as `solve`'s on every existing
      solver fixture that has no turn in its state, and its `states`
      count is no larger.
- [ ] Two states with equal keys and different turns are kept once:
      `states` counts one.
- [ ] The book's puzzle's level 5 is solved by `LineBot::new` within
      `Limits::DEFAULT`; no step of `site/tutorial/` calls `with_states`.
- [ ] The grid template's shipped stage still proves winnable within
      `Limits::default()`, as `the_shipped_stage_is_proved_winnable`
      says.
- [ ] A stage whose search stops at its limit (the walled-off test with
      `with_states(200)`, and a reachable stage with
      `with_states(200)`) gives a warning: `shuyi check` on a new grid
      game with that map answers `ok`, `warnings` holds the message on
      `files/stage.map`, and `errors` is empty.
- [ ] A stage that can't be won (`a_piece_walled_in_alone_can_never_win`)
      still fails `check` with its error.
- [ ] `check`'s JSON for a game with no warnings has `"warnings": []`,
      and an answer without the field still parses.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`search/tests.rs`): the keyed fixture solved where the unkeyed
  one hits its limit; equal keys kept once; the keyed and unkeyed lines
  equal on the existing fixtures; slicing a keyed `Solver` by 1, 7 and
  unlimited gives the same answer.
- Unit (`check.rs`): a warning leaves `ok` true and goes to `warnings`;
  an error with a warning fails; the atlas check still runs when the
  list holds warnings alone.
- Integration: the template's `tests/stage.rs` (the warning, the error,
  the bigger stage); the book's `tests/tools.rs` over every level at the
  default limits.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
