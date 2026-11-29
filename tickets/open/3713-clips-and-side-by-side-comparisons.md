---
id: "3713"
title: "`clip` makes a GIF from a replay with no window, and compare plays one seed two ways side by side"
type: feature
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3713 — Clips and A/B comparisons

> may be unparked alone.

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

A designer-level user is shown the game, never code. Feel questions need
something to look at: the same seed played under option A and option B.
Shuyi's replays are exact, so the two clips differ only by the option.
Today `frame_png` gives one PNG, and GIF and APNG appear only as input
flipbooks (2248). Nothing makes a moving picture from a replay.

## Nick input

None.

## Scope

**In:**
- A contract operation `clip`: a replay and a step span → a GIF, frames
  from the same headless path as `frame_png`, a frame stride and a size
  cap.
- `compare`: two settings (a RON value each) on one seed and inputs →
  one side-by-side GIF and a table of the scene's numbers at the end.
- A GIF encoder crate under MIT or Apache-2.0 (checked with
  `cargo deny`), in `shuyi-cli` only: it is never in a game's build, so
  rule 13's size toggle doesn't apply; the ticket's PR says so.
- Schemas, `docs/contract.md`, the contract version.

**Out (do not do):**
- MP4: no permissive encoder is assumed; a later ticket if one is found.
- A hosted share link (2611 is local only).

**Estimated size:** about 900 lines (code 400, tests 350, docs 150).

## Implementation steps

1. Pick and check the encoder's license.
2. `clip` over the replay runner.
3. `compare`.
4. Contract, skills, book.

## Acceptance criteria

- [ ] `clip` on a fixed replay gives the same bytes on two runs.
- [ ] `compare` of one value against itself gives two identical halves.
- [ ] `cargo deny` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: a clip's digest. Unit: the span and stride; the size cap.

## Completion notes
