---
id: "3733"
title: "A ticket says how many agents its session uses (one by default, a handful for research and retro), and the run's cap is the lower of the user's agent count and what the machine can build at once"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3733 — Agents per ticket, and a cap the machine sets

## Context

Nick, 2026-12-02 (`docs/decisions.md`, *the studio's layers serve the
engine too, and sessions talk while they work*, its rules on the loop):
"each ticket would get its own sub-session, potentially using multiple
agents per session (defaulted to not and only using rec model / effort,
but for research type tickets I find ultracode with a handful agents
[works] ok, and retro often needs a few agents too)", and a run goes "up
to a hardware limited cap (i.e on a powerful machine like mine, maybe
10 sessions can run at once)".

Two limits, counted apart:

- **Agents:** the user's agent count is a hard cap over a whole run,
  follow-ups included; ADR-0187 §2's `Params::cap` holds it today, as a
  count of items.
- **Sessions that build:** each worker session has its own worktree and
  `target/`, and runs cargo. That is what the machine bounds (cores,
  memory, the disk under the worktrees), not the agent count: a
  research ticket's read-only agents build nothing.

A ticket's `model` and `effort` lines already pick the worker's model
(`tickets/README.md`); nothing says how many agents it may use.

**Either order with 3701:** if 3701 is done, add `Item::agents` and
`Params::sessions`, and make `plan` count each item's agents against
`cap` and each running item against `sessions`; if not, nothing to do
(3701 builds them with these fields).

**Either order with 3708:** if 3708 is done, its conduct skill starts
each worker with the ticket's `agents`, model and effort; if not,
nothing to do (3708 reads them).

## Nick input

None.

## Scope

**In:**
- **`agents:` in a ticket's frontmatter**, optional, 1 by default, at
  most 8. It counts the worker itself: `agents: 4` is the worker and
  three sub-agents, and the planner reserves four. The ticket lint accepts it and refuses another value;
  `tickets/README.md` and `TEMPLATE.md` say what it means; the
  `write-ticket` skill says when to set it: a research ticket 3 to 5,
  the work of a skill that fans out by itself (`retro`) its own count.
  A game's item (`work/W-NNNN.md`, 3709) gets the same field.
  **Either order with 3709:** if 3709 is done, add the field to its
  item format and `shuyi check`; if not, nothing to do (3709 adds it).
- **Each open research ticket** (a title starting `Research:`) gets
  `agents: 4` unless its scope says one is enough.
- **The worker's instructions** in the `work-ticket` skill: with
  `agents: 1`, no sub-agents at all, the harness's own lookup agents
  included (each counts as an agent); with
  more, up to `agents − 1` sub-agents beside the worker, read-only unless the ticket's scope says
  otherwise. In Claude Code a fan-out of more than two runs as a
  workflow script, which the harness starts only on the user's opt-in;
  the skill says how the user's opt-in reaches a worker, checked
  against the harness's docs on the day.
- **The machine's cap:** `shuyi work cap [--json]` measures the logical
  cores, the free memory and the free disk on the worktrees' volume,
  and divides each by one building session's cost, measured on this
  repository (a seeded worktree's `target/`, cargo's peak memory with
  its default jobs). It answers the lowest of the three with the bound
  that set it (`sessions: 10, bound by memory (64 GiB / 6 GiB)`). The
  costs live in `tools/resources.ron` for the engine and in
  `shuyi.ron`'s `direction:` for a game; the measuring is I/O, so it is
  in `crates/cli`, never in `shuyi-work`.
- **The run's caps:** `agents` is the user's count; `sessions` is the
  lower of the user's count and `cap`'s answer. `status` (3705) shows
  both and what bound each. **Either order with 3705:** if 3705 is
  done, add both lines to `status`; if not, nothing to do (3705 shows
  them).
- Cargo's jobs per worker: with `sessions` above one, each worker's
  cargo gets `--jobs` of the cores divided among the running sessions,
  so ten builds don't each claim every core.
- **From 2925** (`docs/research/2925-skills-as-glue.md`, rows 39 and 41): one table,
  `tools/roles.ron`, maps each role (planner, worker, validator,
  retro) to a member of the ticket's model pair and an effort, the
  validator taking the other family when both are available, and
  otherwise the available member or an override the user chose. How
  deep sub-agents nest is the
  harness's own limit, never set in a skill.

**Out (do not do):**
- The loop and the course: 3732.
- Choosing a model per ticket: the `model` line already does.

**Estimated size:** about 900 lines (code 400, tests 300, docs and
skills 200).

## Implementation steps

1. The frontmatter field, the lint, the README, the template and the
   `write-ticket` skill; set it on the open research tickets.
2. `shuyi work cap`; measure one session's cost here and record it.
3. The jobs split per worker.
4. The `work-ticket` skill's part; `sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] The ticket lint refuses `agents: 0` and `agents: 9`, and accepts a
      ticket without the field.
- [ ] With a cap of 4, one ticket of `agents: 4` runs alone, and the
      skill lets its worker start at most three sub-agents.
- [ ] `shuyi work cap` on a machine whose memory allows fewer sessions
      than its cores names memory as the bound (a test with the
      measures injected).
- [ ] With a user count of 12 and a machine cap of 10, `sessions` is 10
      and `agents` is 12.
- [ ] The completion notes give the measured cost of one building
      session and `cap`'s answer on Nick's machine.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cap's division and its bound, with injected measures; the
  lint's field.
- Integration: `shuyi work cap --json` on the test machine answers a
  number of at least one.

## Completion notes
