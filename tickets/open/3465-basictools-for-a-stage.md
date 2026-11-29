---
id: "3465"
title: "`BasicTools` for a game with a stage: its scene, events, seed, tick replay and one-bit look given as functions, so a short-path game writes no `GameTools`"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3465 — `BasicTools` for a game with a stage

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
A game on the short path hands itself to the engine's tools with
`BasicTools` (`crates/cli/src/basic.rs`), which gives `frame-png`,
`lang-status`, `check`, the controls, `bake` and a session. As soon as the
game has a stage, it writes all of `GameTools` instead:
`examples/snake/src/tools.rs` is 171 code lines, of which only
`StageData` (28, what the scene's data holds) is the game's. The rest:

- `OPTIONS` and `seed_of` (17): a `--seed` for the first run;
- `Tools` and `impl Tools` (31): a Harness with the seed set in the game's
  own part, and the one-bit skin read from `palette.ron` and
  `palette@onebit.ron`;
- `scene` (7), `events` (4), `session_of` (7): a `Headless` session with
  the stage's scene and events (`with_scene`, `with_events`,
  `crates/cli/src/contract/session.rs`);
- `impl GameTools` (57): five methods that only call `BasicTools`'s
  (`lang`, `check`, `font_atlas`, `controls`, `bake`), and `replay`, a
  `TickRecord` read and played with `replay::ticks` from a first state
  built from the game's part and the record's seed;
- `lines` (4), the errors as `check` prints them.

ADR-0036 says a game grows by adding a part, not by writing all of
`GameTools` for one method. 2558 (open) gives `BasicTools` a game's own
formats for `import`, in the same spirit.

## Nick input

None.

## Scope

**In:**
- Builder methods on `BasicTools<A, T>`, each optional, each a function of
  the game's types:
  - the scene of a stage screen `S` (`h.screen::<S>()`), its map's text
    and its data (`Scene::new(..).with_data(..)`), with the error "no run
    is open" when `S` isn't on the stack;
  - the events of the stage `S`, each as its `Debug` text unless given;
  - a `--seed N` option that sets the game's part's seed (a function
    `fn(&mut T, u64)`), for `frame-png`, `run` and `scene`;
  - `replay` of a `TickRecord`: a function from the game's part and the
    record's seed to the first state, and the outcome's text, played with
    `replay::ticks`;
  - the one-bit look: the pattern map's file beside `palette.ron`
    (`palette@onebit.ron` by default), the same on every one-bit target.
- `examples/snake/src/tools.rs` becomes the builder and `StageData`
  (about 45 code lines, from 171); `examples/tools.rs` is the `blank`
  template's again.
- The `blank` template's generated `stages::tools()` and its docs say how
  a stage adds these.

**Either order with 2558:** if 2558 is done, keep its game formats on the
builder beside these; if not, nothing to do (2558 adds its formats to
`BasicTools` beside whatever builder methods it has then).

**Out (do not do):**
- `playtest` and bots for a tick game (2787's **Out**).
- The grid template's part's own `GameTools` (a turn game with a bot):
  its tools stay, until a ticket moves turn games' replay and playtest
  here too.

**Estimated size:** about 1,000 lines (code 450, tests 350, docs 200).

**Split:** past 1,000 lines, split off the tick replay and the one-bit
look into a new ticket.

## Implementation steps

1. The builder methods, each with a test through the contract
   (`crates/cli` tests that drive `GameTools`).
2. Snake moved onto them; its `tests/it/tools.rs`, `contract.rs` and
   `playthrough.rs` pass unchanged, and `cargo shuyi replay
   tests/records/seed-1.ron` still replays.
3. The template's docs and the `shuyi-tools` skill (if one writes
   `GameTools` by hand for a stage) follow.

## Acceptance criteria

- [ ] `examples/snake` has no `impl GameTools`.
- [ ] `cargo shuyi scene --json`, `replay`, `frame-png --seed 2` and
      `check --target playdate` on snake answer as before (its tests).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit or contract tests of each builder method, its absence included
  (`replay` without one is unsupported, as today).
- Snake's own tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
