---
id: "3702"
title: "The engine's ticket commands plan with shuyi-work, and their answers stay as they were"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3701", "3570", "3571"]
nick_input: none
completed:
---

# 3702 — The engine's ticket tools on the planner

> **Replaced, to be deleted by 3758** (`docs/decisions.md`, 2026-12-03:
> the orchestrator leaves the engine as Shuyi Crew). Don't start it.

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*),
as amended on 2026-12-02 (*the studio's layers serve the engine too,
and sessions talk while they work*), shape this ticket, and where its
text below says otherwise they win:

- **The studio is for games first, and its layers serve the engine
  too** (amended 2026-12-02). It is for every game made with Shuyi, and
  Nick tries it first on Visions of Shuyi's work; where a game's need and
  the engine's pull apart, the game's wins. The decision lists which
  layers serve the engine's own tickets.
- **Harnesses first, at tier 2.** It rides on the agent tools people
  already use (Claude Code, Codex, Cursor), through skills, MCP, and
  plugins and mods that change the harness's own UI and behaviour
  (3721). A Shuyi app of our own, Shuyi Studio (a working name), is the
  tier 3 north star (3718).
- **Four control levels:** `engineer`, `designer`, `director` (approves
  the vision at milestones, not each feel choice) and `one-shot`.
- **The floor**, at every level: money, accounts, publishing, licenses,
  and anything that leaves the machine (an upload, a push, a message).
- **Rule 1 holds per worker:** each worker works one ticket or item, one
  branch, one PR; one chat may conduct several at once, up to the
  user's agent count.
- **No token budget to ask about:** the runs use Nick's subscription.

The engine's own tickets are where the planner proves itself first: they
have the history (3571's backtest) and Nick's parallel sessions. After
3701, two copies of the score would drift. This ticket makes
`tickets ready --parallel`, `tickets conflicts` and `tickets doubt` call
`shuyi-work`, with their output unchanged.

**From the retro of PRs #720–#830 (2026-12-04):** new coordination
commands are built in `shuyi-work`, not added to `crates/xtask`. The
window put about 14,000 lines into `crates/xtask`
(`git diff --stat 6c9d3233 0839c3e5 -- crates/xtask`): `footprint`
(#794), `conflicts` (#799), `doubt` (#806, #810), `ready` (#819) and
`peers` (#827). Each new one there would be one more for this ticket to
port. So 3569's wave and 3572's claims are written on `shuyi-work` from
the start, and this ticket ports only what is in `crates/xtask` already.

**From 3570 (done):** `tickets doubt` is `crates/xtask/src/tickets/doubt.rs`:
`doubts` reads nothing (the open tickets as `Open`, the names the code
has, the vocabulary), and `run` reads the repository, `git grep` and
[`tools/vocabulary.ron`](../../tools/vocabulary.ron).

## Nick input

None.

## Scope

**In:**
- `crates/xtask` depends on `shuyi-work` (the edge in `tools/layers.ron`).
- `conflicts.rs`'s score replaced by calls to `shuyi_work::pair`, and
  `doubt.rs`'s walk of `blocked_by` (`waits_on`, `settled`) by the
  crate's `Graph`. The text and JSON output are kept byte for byte,
  pinned before the change by a snapshot test.
- **No new coordination logic in `crates/xtask`** from here on: a
  command that picks, scores, claims or addresses is a thin adapter over
  `shuyi-work`. `tickets/README.md`'s paragraph on `touches:` and
  `tickets conflicts` says so in one sentence, for the next ticket's
  author.
- **Either order with 3569:** if 3569 is done, `crates/xtask` already
  depends on `shuyi-work` and `tickets ready --parallel` already calls
  `plan`: snapshot it and leave it. If not, add the dependency and its
  edge in `tools/layers.ron` here, and 3569 calls `plan` when it lands.
- `ticket-lint` uses `shuyi_work::check` for cycles, replacing 3566's
  walk.

**Out (do not do):**
- Any new behaviour.

## Implementation steps

1. Snapshot `tickets conflicts` and `tickets doubt` on a fixed tree
   first, and `tickets ready --parallel` if 3569 is done.
2. Swap the logic; the snapshots stay green.
3. Remove the old code.

## Acceptance criteria

- [ ] The snapshots of `tickets conflicts` and `tickets doubt` are
      unchanged, and that of `tickets ready --parallel` if 3569 is done
      (otherwise 3569 writes it on `plan`).
- [ ] 3571's backtest numbers are unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: `tickets conflicts` and `tickets doubt` on a fixed tree,
  and `tickets ready --parallel` if 3569 is done.

## Completion notes
