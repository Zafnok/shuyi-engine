---
id: "3568"
title: "cargo xtask tickets conflicts says which tickets may run together, against each other and against open PRs, and why"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["3567"]
nick_input: none
completed:
---

# 3568 — Which tickets may run together

## Context

Nick runs several ticket sessions at once. `blocked_by` says what must
finish first and caught none of the 61 real conflicts in the history
(the study of 2026-11-28). 3567 predicts each ticket's files and
resources. This ticket turns two predictions into a verdict: together, or
apart with a reason, such as "apart: both write
`registry:contract-version`". An open PR's real diff counts as its
footprint, read the way `open_pr_paths` in `crates/xtask/src/ids.rs`
already reads `gh pr list --json number,files`.

**From 3567 (done):** a ticket's footprint is
`tickets::footprint::predict(id, touches, body, &resources, &repo) ->
Footprint { paths, resources, lift_words }` (`crates/xtask/src/tickets/footprint.rs`),
each resource entry with its `Kind` (`Exclusive`, `Append`,
`Ordinary(permille)`). `tools/resources.ron` is read with
`deny_unknown_fields` into `footprint::Resources`, so `hold_at_permille`
and `hold_lift_permille` are new fields of that struct, and its lint
(`Resources::check`) is the place to bound them. `LiftWord` already holds
`lift_permille` and `support`.

The score, from the study's conflict model, in whole numbers
(permille): apart when a shared resource is `Exclusive`; apart when both
tickets name a `lift_words` word whose lift is at or above
`hold_lift_permille` (default 3000: `sprite` and `skin`, about 29 of the
history's 762 pairs, 3.8%), so Nick's example "two tickets that mention
sprites" is held apart even when neither names a file; else `1000 −
Π(1000 − p)` over shared paths and shared lower-lift words, with `p` the
resource's `prior_permille`, a word's measured `P(conflict)`, or a
default by file kind (`.rs` 350, Markdown 300, `ci.yml` 100, `Append`
0), apart at or above `hold_at_permille` (default 500). Both thresholds
live in `tools/resources.ron`. Baselines from the held-out half of the
history: named files alone caught 57% of conflicts flagging 22% of
pairs; with co-change, 78% flagging 49%. No up-front predictor is good
enough alone; 3703's watcher and 3704's queue catch the rest.

## Nick input

None.

## Scope

**In:**
- `crates/xtask/src/tickets/conflicts.rs`: `pair(a, b, resources) ->
  Verdict { together: bool, score_permille: u16, reasons: Vec<String> }`,
  a pure function (no I/O, no clock, no floats: whole permille) over two
  footprints, so 3701 moves it into `shuyi-work` unchanged.
- `cargo xtask tickets conflicts NNNN MMMM … [--json]`: every pair among
  the named tickets.
- `--open`: each named ticket against every open PR, a PR's ticket read
  from its title with `pr::pr_kind`, its files from `gh`. When `gh`
  fails, a warning, as `next-id` does.
- `hold_at_permille` and `hold_lift_permille` in `tools/resources.ron`.
- Docs: the `work-ticket` skill's §1 says to run `tickets conflicts
  <picked> --open` before starting, and to pick another ticket when it
  says apart, saying why in one sentence.

**Out (do not do):**
- `tickets ready --parallel`: 3569.
- Learned per-file weights: 3571 adds them and this score reads them.
- Claims before a PR exists: 3572.

**Estimated size:** about 900 lines (code 380, tests 420, docs 100).

## Implementation steps

1. `conflicts.rs`: `pair` with the exclusive rule first, then the score;
   reasons sorted.
2. Generalise `open_pr_paths` in `ids.rs` into `open_prs(root) ->
   Vec<OpenPr { number, title, files }>` and keep its old callers.
3. `main.rs`: the command, `--open`, `--json`.
4. The `work-ticket` skill's §1 line; `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.
5. Run it on the ten ready tickets `tickets ready` would list (or the
   first ten `status: todo` with no open blocker, if 3514 isn't done);
   paste the matrix in the completion notes.

## Acceptance criteria

- [ ] Two tickets both naming `crates/cli/src/contract.rs` are apart, the
      reason naming `registry:contract-version`.
- [ ] Two tickets sharing only `docs/adr/README.md` are together.
- [ ] Two tickets that both say "sprite" and name no file in common are
      apart, the reason `both say "sprite" (lift 4.8)`.
- [ ] Two tickets that both say "book" and name no file in common are
      together.
- [ ] Two tickets that both say "schema" (lift 2.8, P 220) and share one
      `.rs` file score 493 and are together; with a second shared `.rs`
      file they score 671 and are apart (terms multiplied in ascending
      order, floored to whole permille after each step).
- [ ] Two tickets sharing three `.rs` files score 726 permille (the
      product of the `1000 − p` terms floored to whole permille after
      each step: 422, then 274) and are apart at the default hold.
- [ ] Two tickets sharing one `.rs` file score 350 and are together.
- [ ] A ticket against an open PR that touches `versions.json` is apart
      when the ticket predicts it.
- [ ] `--json` output is stable across runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each acceptance case; the score at the hold's edge on both sides;
  a PR title that names no ticket.
- Unit: `open_prs` parsing a fixed `gh` answer.

## Completion notes

## Progress

- Steps 1–3: `conflicts.rs` (`pair`, `pr_footprint`, `report`, `run`), `OpenPr.title`, the command and its usage, the holds in `tools/resources.ron` with their lint, each lift word's `p_permille`; xtask's conflicts and footprint tests pass. Next: step 4, the skill's §1 line.
