---
id: "3580"
title: A red main opens an issue, and the next session fixes main before its own ticket
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3580 — A red main opens an issue, and the next session fixes main before its own ticket

## Context

Two PRs, each green on its own base, broke `main` once merged close
together four times: 2026 (#83 and #84), 2072, 2276 (#536 and #537) and
3550 (#666, #669 and #672). Each time `main`'s CI and every open PR's
went red until someone noticed (the survey in 3574). Nick declined the
rule that stops it before the merge, an up-to-date branch or a merge
queue, because it slows concurrent development (decision of
2026-11-28). So the guard is after the merge: the red is reported at
once, and fixed first.

`ci.yml` already runs on a push to `main`. Nothing reads its result.
`.github/workflows/dependabot-waiting.yml` (2057) shows the pattern: a
workflow keeps one issue, and `work-ticket` §1 checks it first.

**Either order with 3755:** if 3755 is done, the issue names each failed
job's claim (`cargo xtask fix who <key>`), and the rule in §1 is "claim
it or wait on its owner" (`cargo xtask fix claim`, `fix wait`), not "fix
`main` first"; if not, nothing to do (3755 adds both).

## Nick input

None.

## Scope

**In:**
- `.github/workflows/main-red.yml`, on `workflow_run` of CI completed
  on `main`: on a failure, it opens (or comments on) one issue labelled
  `main-red`, naming the run, its failed jobs and the commits since the
  last green run; on a success, it closes the issue with a comment
  naming the run. Least permissions (`issues: write` only), pinned
  actions, and a clean zizmor audit.
- `work-ticket` §1: before choosing a ticket, `gh issue list --label
  main-red --state open`; when open, fix `main` first (one small PR,
  titled for the issue, whose ticket is written with `write-ticket` as
  *A bug the game's pin move finds* says), and tell the user.
- `run-gates`, *When CI fails but local passes*: a failure that `main`
  has too is the issue's, not the PR's.

**Out (do not do):**
- Any ruleset or setting (Nick's decision of 2026-11-28).
- Reverting a merge automatically.

## Implementation steps

1. Write the workflow; test its script's choice of open, comment or
   close on fixtures of the `workflow_run` payload, if the logic lives
   in a script (`scripts/` or `cargo xtask`).
2. Edit `work-ticket` §1 and `run-gates`, then `pwsh -File
   scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] A failed CI run on `main` opens one `main-red` issue, a second adds a comment, and a green run closes it.
- [ ] `work-ticket` §1 checks the issue before choosing a ticket.
- [ ] zizmor passes on the new workflow.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the choice of open, comment or close, on payloads of a failed
  run with no issue, a failed run with one, and a green run with one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
