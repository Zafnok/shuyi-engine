---
id: "3571"
title: "cargo xtask conflict-report replays concurrent ticket PRs each week, learns per-file conflict rates, and backtests the conflict check"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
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

**From the retro of PRs #720–#830 (2026-12-04):** since 3568
(#799), the `work-ticket` skill's §1 switches to another ticket when
`tickets conflicts <picked> --open` says `apart` from an open PR. That
check rests on the unmeasured priors above. On its own trial (3568's
notes), it held **0 of 500** ticket-and-PR pairs apart, the only pairs
the skill asks about, and 17 of 45 ticket pairs. Nothing yet says
whether an `apart` is right. So this ticket comes **before 3569 and
3572**, which build on the verdict, and each of them waits for it.
Its work starts by making `apart` a report and not a reason to switch
(step 1). Its backtest then sets which reasons switch.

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

**Either order with 3914:** if 3914 is done, its report
(`docs/research/3914-coordination-tools.md`) lists, for its 50 PRs, the
concurrent pairs and which conflicted, replayed by hand: run this
ticket's replay over the same PRs and note in the completion notes any
pair where the two disagree; if not, nothing to do (3914 reads this
ticket's report).

## Nick input

None.

## Scope

**In:**
- `cargo xtask conflict-report [--since YYYY-MM-DD] [--json]` in a new
  `crates/xtask/src/conflict_report.rs`:
  1. merged `[NNNN]` PRs from `gh pr list --state merged --json
     number,title,createdAt,mergedAt,mergeCommit`;
  2. concurrent pairs (open windows overlapping), each replayed from
     the PRs' own heads (`refs/pull/<n>/head`; B's newest first-parent
     commit that doesn't hold A's squash commit), with `git merge-tree
     --write-tree --merge-base=$(git merge-base A0 B0) A0 B0`: a squash
     commit already holds B's merge of A, so a real conflict would
     replay clean.
     - **A B rebased onto A:** when that B0 is an ancestor of A's squash
       commit (`git merge-base --is-ancestor B0 <A's squash commit>`),
       every commit of B's own holds A, and B0 is `main`'s, not B's.
       Then B0 is the `beforeCommit` of B's last
       `HeadRefForcePushedEvent` (GraphQL, the PR's `timelineItems`)
       whose `afterCommit` holds A, when that `beforeCommit` doesn't
       hold A and `git fetch origin <oid>` gets it.
     - **Unreplayable:** a pair whose B0 isn't B's own either way is
       counted unreplayable, never clean. Each such pair is listed by
       its PR numbers, and the report gives its count beside the
       replayed pairs' and leaves it out of every rate and of the
       backtest;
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
- **The `work-ticket` skill's §1, before anything else.** An `apart`
  from `tickets conflicts <picked> --open` is reported, with its reason,
  in the one sentence about the pick, and the session keeps its pick.
  Once the backtest is in, an `apart` switches tickets only for a reason
  whose measured precision on the later half is at least 0.5: an
  `Exclusive` resource with support of at least 4, a word over
  `hold_lift_permille`, or a score at or over `hold_at_permille`. The
  skill names those reasons, the precision of each and the report that
  measured it. Any other `apart` is still only reported. The measured
  reasons are data as well: `tools/conflict-precision.ron` lists each
  kind of reason with its precision in permille, its support and the
  report's date. `tickets conflicts` marks an `apart` `trusted` by
  the switching rule's own test: its reason's kind is listed at 500
  permille or more, and for an `Exclusive` resource that resource's own
  support is at least 4. 3569's wave holds a ticket only on a trusted
  `apart`.
  `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.

**Out (do not do):**
- Semantic conflicts other than renumbers: the merge queue's (3704).
- What builds on the verdicts: the wave (3569) and claims (3572). Each
  waits for this ticket.
- Changing 3568's hold threshold: a session that reads the report
  may, with the backtest numbers in its PR.

**Estimated size:** about 1,500 lines (code 660, tests 490, fixture
excluded, workflow 50, docs 150).

**Split:** past 1,000 lines, split off the word lifts, `--write-weights`
(step 6) and the weekly workflow (step 8) into a new ticket. This PR
keeps the skill's step 1, the replay, the per-file rates, the predictor
and registry backtests (step 5) and the switching rule built on them
(step 9). 3569 and 3572 wait for those, so they stay here.

## Implementation steps

1. The `work-ticket` skill's §1: an `apart` is reported and the pick is
   kept (the first commit, before any code).
2. The PR list and the concurrent pairs.
3. The replay in a temporary bare clone (`git clone --bare` of the
   checkout), never the worktree.
4. Rates, renumbers and the report text.
5. The predictor backtest through 3568's `pair`, with the precision of
   each kind of reason.
6. `--write-weights` and the read in `conflicts.rs`.
7. The fixture writer (`--write-fixture`) and the two tests.
8. The workflow; `cargo xtask gates --fast` for zizmor.
9. `tools/conflict-precision.ron` from step 5's precisions, the
   `trusted` mark in `tickets conflicts`' text and JSON, and the skill's
   switching rule on it.
10. Docs: `docs/README.md` row; the report's numbers in the completion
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
- [ ] The `work-ticket` skill switches tickets only on the reasons whose
      measured precision is at least 0.5, names each with its number,
      and otherwise reports the `apart` and keeps the pick.
- [ ] `tools/conflict-precision.ron` lists each kind of reason with its
      precision and support. `tickets conflicts` marks `trusted` exactly
      the `apart` verdicts whose reason is listed at 500 permille or
      more and, for an `Exclusive` resource, whose support is at least
      4. A test on a fixed file has an `Exclusive` `apart` whose kind
      is listed above 500 permille but whose resource has support 3:
      it isn't trusted.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: concurrency from fixed times; rates from fixed pairs; renumber
  subjects; the half split.
- Integration: two branches in a temporary repository replayed to one
  conflict. A B rebased onto A's squash commit replays from its
  pre-rebase head when a fake force-push event gives it. When none
  does, the pair is counted unreplayable and never clean.
- Backtest: the two fixture tests.

## Completion notes

## Progress

- Steps 2–5, 7 and 9's code: `conflict-report` replays 1,496 pairs, writes the fixture and `tools/conflict-precision.ron`; the backtest and trust tests pass. Next: the skill's switching rule, the split ticket, docs, notes.
