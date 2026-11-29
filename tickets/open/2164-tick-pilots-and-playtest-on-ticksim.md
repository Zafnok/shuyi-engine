---
id: "2164"
title: "Pilots for tick games: a seeded input maker per seat, a lookahead pilot on copies, and `shuyi playtest` judging tick games by the same checks"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2164 — Pilots and playtest for tick games

## Context

2739, 2776, 2787 and 2788 each say "a bot trait for tick games, and
`playtest` on a tick game: a ticket of its own". None was written.

Vitric's playtest swarm (with lookahead search: snapshot, roll forward,
score, restore) plays real-time games, and so does Arcane's test
tooling. Shuyi's playtest runner (`shuyi_core::bots::playtest`) is
bound to `TurnRules + Sides`. Its checks read only `Measures`
(`BTreeMap<String, i64>`), so `judge` serves tick games unchanged.

## Nick input

None (Q1).

## Scope

**In:**
- `shuyi_core::bots::tick` (`no_std`):
  - `Pilot<S: TickSim>`: `fn input(&mut self, sim: &S) -> SeatInput`,
    seeded by `bot_seed`;
  - `RandomPilot` over a list of `ActionId`s;
  - `LookaheadPilot<E>`: each `every` steps, for each of a few moves
    (2163's `Move`) it clones the sim, rolls forward `horizon` steps,
    and scores with `E: Fn(&S) -> i64`. It keeps the best, in work
    units (3009's `think::Progress` if done).
- `TickEntrant<St, S>`, beside `Entrant`: `start`, `pilots(seed)` per
  seat, `measure` (observing each step's events), `record` (a
  `TickRecord`), and `steps` as the limit.
- `playtest::run_ticks`: plays tries of tick entrants into the same
  `Tried` and `judge`. The CLI's `PlaytestPlan` accepts tick entrants.
- Snake's tools get a plan: `random` and `lookahead` entrants, a measure
  `score`, and a band check.
- **Either order with 3009:** if 3009 is done, `LookaheadPilot` spreads
  by `think::Progress`; if not, it runs whole per decision and 3009
  adds slicing.
- **Either order with 2163:** if 2163 is done, reuse its `Move`; if
  not, define `Move` here and 2163 reuses it.

**Out (do not do):**
- The soak of tick sims (2549).
- Trails' own bot (2788 keeps its game bot).

**Estimated size:** about 1,400 lines (code 650, tests 550, docs 200).

**Split:** past 1,000 lines, split off `LookaheadPilot` into its own
ticket.

## Implementation steps

1. Read `bots/playtest.rs`, `bots/rollout.rs` (the lookahead pattern on
   copies), `tick.rs`, and snake's `tools.rs`.
2. Write `bots/tick.rs` and `run_ticks` with fixture tests.
3. Wire the CLI's plan and snake; update `shuyi-balance-bots`.

## Acceptance criteria

- [ ] Snake's `lookahead` entrant eats more than `random` in 20 tries,
      judged by a `Median` check.
- [ ] The report of a tick game is the same for any `--threads`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: pilots on a fixture sim; seed rules.
- Integration: snake's playtest through the op.

## Completion notes
