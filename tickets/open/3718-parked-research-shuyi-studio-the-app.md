---
id: "3718"
title: "Parked: Research: Shuyi Studio, an app of our own over shuyi work: one chat, the game as the main surface, status, questions and clips, and a toolchain a non-coder never installs by hand"
type: research
milestone: "Engine: studio"
tier: 3
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["3717", "3526"]
nick_input: decision
completed:
---

# 3718 — Research: Shuyi Studio, the app

> **Parked** (Nick, 2026-11-28, `docs/decisions.md`, *the north star*): Shuyi Studio, an app of our own, is the tier 3 north star, after the harness-first studio (tier 2) and its long-horizon eval (3717). Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

> **Moving to Shuyi Crew** (`ibasho-corp/shuyi-crew`) with 3758
> (`docs/decisions.md`, 2026-12-03). Don't start it in the engine.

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

Harnesses serve an engineer. A designer and a one-shot user are served
by no coding harness: they need the game as the main surface, an inbox,
clips, and no toolchain install (Rust, and on Windows MSYS2). Roblox,
Wanaka and Rosebud own their pane; Shuyi owns none. A full app is months
of work and maintenance that never ends. Because all state is data
(3705), a view would be a view, not a second system. 3526 decides
the editor's path, which may host it.

## Nick input

**Decision:** the app's name ("Shuyi Studio sounds ok but we can
workshop other names", Nick, 2026-11-28) and the option to build. Nick
chose on 2026-11-28 to build it later, after the harness-first studio,
so the research is how, not whether. On the toolchain, Nick: "if the
release download doesn't violate license terms or cost money then we
can do that": the research checks each bundled tool's license against
ADR-0002 §8 (a GPL compiler in a download is the case to settle) and
otherwise has the app run 3582's `shuyi setup`, which installs the
official toolchain from its own sources.

## Scope

**In:**
- From 3717's runs: where designer and one-shot arms stall (setup,
  reading status, questions, clips).
- Options with costs: no view; a local web page served by `shuyi work`
  over `status`, questions and clips beside the harness's chat; the
  editor of 3526's path; a hosted build.
- An ADR draft for the chosen option, and the tickets it needs.

**Out (do not do):**
- Building any of it.

**Estimated size:** about 500 lines (an ADR draft and tickets).

## Implementation steps

1. Read 3717's results; list the stalls with numbers.
2. Cost each option; ask Nick.
3. Write the ADR and tickets for the answer.

## Acceptance criteria

- [ ] Each option has a cost in tickets and an upkeep estimate.
- [ ] Nick's answer is in `docs/decisions.md`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (research).

## Completion notes
