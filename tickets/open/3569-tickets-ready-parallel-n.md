---
id: "3569"
title: "cargo xtask tickets ready --parallel N picks N ready tickets that may run together, and says why each other one waits"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3514", "3568", "3571", "3701"]
nick_input: none
completed:
---

# 3569 — N ready tickets that may run together

## Context

3514 lists the ready tickets in order. 3568 says whether two tickets
may run together.

**From 3568 (done):** `tickets::conflicts::pair` gives the verdict on
two footprints, `pr_footprint` an open PR's footprint from
`ids::gh_open_prs` (which carries each PR's title), and `pr_ticket` the
ticket a PR's title names. Its `report` already compares every named
ticket with every open PR and marks a ticket's own open PR apart
(`already open as #N`). Nick starts several sessions at once and today chooses
them by hand; by the study's count of what open tickets mention, about a
third of the next ten ready tickets would race on `contract::VERSION` or
`versions.json`. This ticket picks a wave: the first N ready tickets in
3514's order that are together with each other and with every open PR,
and prints each one it skipped with its reason (Kiro runs waves too; its
docs don't say how it detects shared files or whether it says why).

**From the retro of PRs #720–#830 (2026-12-04):** new coordination
logic is built in `shuyi-work` (3701), not added to `crates/xtask`.
3702 would otherwise port a wave written here a second time ("two
copies of the score would drift", 3702's own words). The window had
already put about 14,000 lines into `crates/xtask`
(`git diff --stat 6c9d3233 0839c3e5 -- crates/xtask`), and 3702 plans to
move `conflicts` and `doubt` out of it. So the wave is 3701's `plan`,
and this ticket is the command around it: it reads the tickets and the
open PRs, calls `plan`, and prints. It also waits for 3571, whose
backtest says which `apart` verdicts can be trusted before a wave holds
tickets back on them.

## Nick input

None.

## Scope

**In:**
- `--parallel N` on `tickets ready`, a thin adapter over
  `shuyi_work::plan` (3701): the ready tickets become `Item`s, each
  with its place in 3514's order as its `rank`, so `plan` keeps that
  order. Each open PR's diff (3568's `pr_footprint`) becomes a
  `Running` item. The open PRs never use up the wave: `Params::cap` is
  N plus the number of `Running` items, and the adapter takes the first
  N of `Plan::run`, holding the rest with `cap`. So whether or not
  `plan` counts running items against the cap, the wave has N tickets
  when N are together. The holds come from `tools/resources.ron`. A
  ticket joins when `plan` runs it. No picking
  or scoring rule is written in `crates/xtask`.
- A ticket an open PR's title names (3568's `pr_ticket`) is held,
  `already open as #N`, whatever `plan` says: a ticket with an open PR
  stays `status: todo`, so the ready list still has it.
- **Either order with 3702:** if 3702 is done, `crates/xtask` already
  depends on `shuyi-work`, with its edge in `tools/layers.ron`. If not,
  add the dependency and the edge here, and 3702 finds them.
- Under the wave, `held:` lines: `3561 held: apart from 3542 (both write
  registry:pack-version)`.
- `--json`.
- The `work-ticket` skill's §1: with several sessions, each takes the
  next of the wave; the line saying so.

**Out (do not do):**
- Claims that make a picked ticket visible before its PR: 3572.
- A wave function in `crates/xtask/src/tickets/ready.rs`: the wave is
  3701's `plan`.
- A best wave over all orders: greedy in roadmap order is the rule;
  a smarter choice is the planner's (3701).

## Implementation steps

1. In 3514's `crates/xtask/src/tickets/ready.rs`, the adapter: the
   `shuyi_work::Graph` from the ready tickets and the open PRs, `plan`,
   and the held lines from `Plan::held`'s `why`, plus the
   `already open as #N` ones it holds before calling `plan`. The `gh`
   read stays in the caller.
2. `main.rs`: the flag and `--json`.
3. The skill line; `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] With three ready tickets where the first two share an exclusive
      resource, `--parallel 2` picks the first and third and holds the
      second with the reason.
- [ ] A ticket apart from an open PR is held, naming the PR number.
- [ ] A ticket an open PR names is held, `already open as #N`, even when
      the PR's diff shares nothing with its footprint.
- [ ] Two ready tickets that both say "sprite" are never in one wave; the
      second is held with the word as its reason.
- [ ] `--parallel 1` picks the first ready ticket that is together with
      every open PR.
- [ ] The wave is `shuyi_work::plan`'s: `crates/xtask` adds no picking
      or scoring rule (its diff calls `plan` and `pair` and defines
      neither).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ready.rs`): each acceptance case on a faked tree and a fixed
  open-PR list, through `shuyi_work::plan`.

## Completion notes
