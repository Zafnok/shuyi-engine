---
id: "3571"
title: "cargo xtask conflict-report replays concurrent ticket PRs each week, learns per-file conflict rates, and backtests the conflict check"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3568"]
nick_input: none
completed:
---

# 3571 — The weekly conflict report and the backtest

## Context

Every number behind the north star's conflict model (15.7% of
concurrent pairs conflicting, 61 real conflicts, `blocked_by` catching
none, the registry rule's 61% at 12.6% held back, the word lifts) was
rebuilt by hand from git and GitHub on 2026-11-28, with scripts that
were not kept. Nothing measures it again, so nobody will know whether
3564 to 3569 helped, and the word lifts 3568 holds pairs apart
on rest on 11 to 100 pairs each. Shuyi's rule is that tests
are the review; a scheduler's tests are a backtest on real history.

**From 3568 (done):** `pair` (`crates/xtask/src/tickets/conflicts.rs`)
scores with priors nothing measured: a file both name by its kind
(`RS` 350, `MARKDOWN` 300, `CI` 100, `OTHER_FILE` 200) and a folder
both write in (`FOLDER` 50), constants there. In `tools/resources.ron`,
each lift word has a `p_permille` (its lift times the study's base
rate, about 78.6 permille), `hold_at_permille` is 500 and
`hold_lift_permille` 3000, and `index:cargo-lock` is `Append` from the
recount's "almost never conflicted". The weights this ticket writes
replace those priors where they have support; the matrix on ten ready
tickets (3568's notes) held 17 of 45 pairs apart.

**Either order with 3730:** if 3730 is done, the learner also counts
each `overlap` reply between two runs the planner let run together as a
conflict of the resources that reply names (its `resources` field),
once per pair and resource however many replies and merge conflicts
say it. The journal never leaves its clone, so the weekly job reads
them from the merged PRs' bodies, their `Overlap:` lines (3730 writes
one per thread), with `gh pr list --json body`; a local run also reads
the clone's journal, and a pair found in both counts once. If not,
nothing to do (3730 writes those lines, and its learning step adds the
count here).

## Nick input

None.

## Scope

**In:**
- `cargo xtask conflict-report [--since YYYY-MM-DD] [--json]` in a new
  `crates/xtask/src/conflict_report.rs`:
  1. merged `[NNNN]` PRs from `gh pr list --state merged --json
     number,title,createdAt,mergedAt,mergeCommit`;
  2. concurrent pairs (open windows overlapping), each replayed with
     `git merge-tree --write-tree --merge-base=B^ A^ B` on the squash
     commits;
  3. per-file `P(conflict | both touch it)` with its support, and per
     word the lift of `P(conflict | both tickets name it)` over the base
     rate, over the tickets' text before the work (the `tickets/open/`
     version at the PR's parent commit), boilerplate stripped;
  4. renumber commits (subjects naming a renumber or "main took");
  5. 3568's verdicts on each pair, from the tickets' text in
     `tickets/done/` (the text after the work: an approximation, said in
     the report), with recall, precision and the share held apart,
     trained on the earlier half and tested on the later half.
- `--write-weights`: writes `tools/conflict-weights.ron` (per path, the
  rate in permille and its support; per word, the lift and its support;
  only with support of at least 4), which 3568's `pair` reads before
  the priors and the seeded `lift_words`.
- **The backtest fixture**: `crates/xtask/tests/fixtures/conflict-pairs.ron`,
  the pairs to the date of this PR, each with both tickets' ids, their
  actual files and the conflicted files. A test holds the registry rule at
  recall ≥ 0.61 and held ≤ 0.13 on it, and 3568's predictor at its
  measured recall in this PR (the number written in the test), so a
  change that lowers either fails.
- `.github/workflows/conflict-report.yml`: weekly, read-only token, the
  report as the job summary. Pinned actions, zizmor-clean.

**Out (do not do):**
- Semantic conflicts other than renumbers: the merge queue's (3704).
- Changing 3568's hold threshold: a session that reads the report
  may, with the backtest numbers in its PR.

**Estimated size:** about 1,500 lines (code 660, tests 490, fixture
excluded, workflow 50, docs 150).

**Split:** past 1,000 lines, split off step 5 (the predictor backtest)
and the word lifts into a new ticket; this PR keeps the replay, the
per-file rates, the weights and the registry rule's backtest.

## Implementation steps

1. The PR list and the concurrent pairs.
2. The replay in a temporary bare clone (`git clone --bare` of the
   checkout), never the worktree.
3. Rates, renumbers and the report text.
4. The predictor backtest through 3568's `pair`.
5. `--write-weights` and the read in `conflicts.rs`.
6. The fixture writer (`--write-fixture`) and the two tests.
7. The workflow; `cargo xtask gates --fast` for zizmor.
8. Docs: `docs/README.md` row; the report's numbers in the completion
   notes beside the study's.

## Acceptance criteria

- [ ] On the history to this PR, the report's count of concurrent pairs
      and conflicts is within 5% of the study's (762 and 120 to
      2026-11-28), or the notes say why not.
- [ ] Per-file rates list `versions.json`, `contract.rs` and `pack.rs`.
- [ ] The word table lists `sprite` with its lift and support, and the
      notes compare it with the study's 4.8 over 13 pairs.
- [ ] `--write-weights` is stable across runs, and 3568 reads it.
- [ ] The backtest tests fail when the registry rule loses a resource.
- [ ] The workflow runs on `workflow_dispatch` and writes the summary.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: concurrency from fixed times; rates from fixed pairs; renumber
  subjects; the half split.
- Integration: two branches in a temporary repository replayed to one
  conflict.
- Backtest: the two fixture tests.

## Completion notes
