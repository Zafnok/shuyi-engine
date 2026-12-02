---
id: "3714"
title: "An item is done only with evidence for each acceptance line, and a fresh validator plays each milestone and files fix items"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3710", "3704"]
nick_input: none
completed:
---

# 3714 — The done veto and the validator

## Context

Nick's answers of 2026-11-28 (`docs/decisions.md`, *the north star*)
shape this ticket, and where its text below says otherwise they win:

- **The studio is for games, not for the engine.** It is for every game
  made with Shuyi, and Nick tries it first on Visions of Shuyi's work.
  The engine's own ticket tools (3564–3573) are separate repository
  work.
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

The strongest pattern in the study is a verifier separate from the
builder: Factory's fresh validators, Roblox's playtester. Factory still
spent 34% of its work on fixes, found that way. Shuyi can do it
reproducibly: a playtest band over fixed seeds gives the same answer
every time, and a failure is a replay id and a tick, not a screenshot.

## Nick input

None.

## Scope

**In:**
- `shuyi work done <item>`: runs the item's acceptance lines (its files
  in `design/accept/`, one per item or pillar, ADR-0187 §1) in its
  worktree; refuses without passing evidence for each; records each
  result's ref in the journal. `Human` lines go to the question queue.
- A validator role in `shuyi-conduct`: after a milestone, a fresh worker
  gets the brief and `design/accept/` only, never the builders'
  transcripts, plays through `playtest` and `replay`, and files fix
  items with the replay and tick.
- Failures reported per level: the engineer gets the error; the designer
  gets "I can't make X work as described; here are two cheaper
  versions"; one-shot gets the end list.

**Out (do not do):**
- Judging fun by a model.

**Estimated size:** about 1,000 lines (code 450, skills 250, tests 300).

## Implementation steps

1. `done` over the acceptance runner.
2. The validator's skill section and fix-item writer.
3. The per-level wording.

## Acceptance criteria

- [ ] `done` on an item whose playtest band fails is refused, with the
      band and the replay ref.
- [ ] A fix item names a replay and a tick that reproduce the failure.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a template game with one passing and one failing line.

## Completion notes
