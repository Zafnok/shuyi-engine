---
id: "3573"
title: "A ticket session writes a Progress section as it goes, so a compacted or new chat continues from it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3573 — A progress note per ticket

## Context

A ticket's memory is its file plus completion notes written at the end.
When the harness compacts a session mid-ticket, what was done, what
failed and what is next live only in the chat's summary, and users of
Claude Code report summaries dropping constraints (the study of
2026-11-28: anecdotes, not measurements). Anthropic's long-running harness
pattern keeps a progress file a new window reads first. The ticket file
on the branch is the right place: it is already read first and travels
with the branch.

## Nick input

None.

## Scope

**In:**
- The `work-ticket` skill:
  - §3: after each implementation step, add one line under a
    `## Progress` heading of the ticket on its branch: the step, what is
    done, the failing check if any, the next step. Commit it with the
    step's code.
  - §0: after a compaction or in a new chat on an existing branch, read
    the ticket's `## Progress`, `git status` and `git log
    origin/main..HEAD` before anything else, then continue from its last
    line.
  - §5: delete the section when the completion notes are written.
- The ticket lint fails a ticket in `done/` with a `## Progress` heading.

**Out (do not do):**
- A harness hook that re-injects it after compaction: 3708.
- A journal of events: 3703.

## Implementation steps

1. The three skill edits; `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
2. The lint check in `crates/xtask/src/tickets.rs`, next to
   `check_done_boxes`.
3. `tickets/README.md`: the section's purpose in one line.

## Acceptance criteria

- [ ] A done ticket with `## Progress` fails the lint, naming the file.
- [ ] An open ticket with one passes.
- [ ] The `work-ticket` skill's §0, §3 and §5 say what **In** says.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two lint cases.

## Completion notes
