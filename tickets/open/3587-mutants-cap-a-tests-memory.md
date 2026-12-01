---
id: "3587"
title: "A mutant that eats memory fails as a mutant, not as a lost runner: cap the mutants shards' test memory"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3587 — Cap the mutants shards' test memory

## Context

Found by 2286 (#734). Its `.tsx` reader moved through its text by adding
up places, and some mutants of those sums made a loop stand still while
pushing to a `Vec` or a `String`. The test then grew without end, and the
shard running it died with "The runner has received a shutdown signal"
(shards 1 and 2 of `mutants (diff)` at 3 minutes, shard 7 after 49
minutes with no log), three runs in a row. The job reports a lost runner,
not the mutant, and every other mutant of the shard goes untested.
2286 rewrote its reader so no single mutant stops a loop; any other loop
in the engine can do the same.

`.github/workflows/mutants.yml` already gives each mutant 720 seconds
(`--timeout 720`), which turns a loop that only spins into a `TIMEOUT`.
A loop that allocates fills the runner's memory long before that.

## Nick input

None.

## Scope

**In:**
- Cap the memory of the tests a mutants shard runs, so a mutant that
  grows without end makes its test fail (and so is caught), and the
  shard goes on to its next mutant. One way: run `cargo mutants` (or its
  nextest test command) under `prlimit --as=<bytes>` or `ulimit -v`, on
  the Linux runners, with a cap well above the largest test's need
  (measure it from the `baseline` job) and below the runner's memory.
  The diff shards and the weekly full shards alike.
- A note in the workflow's comment saying why, naming this ticket.

**Out (do not do):**
- Changing the 720-second timeout, the sharding or the mutants' list.
- The game's mutants workflow (the game's own ticket, if it wants one).

## Implementation steps

1. Read `.github/workflows/mutants.yml` and `.config/nextest.toml`'s
   `mutants` profile.
2. Measure the largest resident memory of the baseline's tests (the
   `baseline` job, `/usr/bin/time -v` or nextest's own report).
3. Cap the shards' test processes (address space or a cgroup) with room
   to spare; check that a build under `cargo mutants` isn't capped too
   low (the build runs in the same job).
4. Prove it on a branch: a deliberate test that allocates in a loop is
   reported as failed by nextest under the cap, and the shard finishes.
   Remove the test before merging.

## Acceptance criteria

- [ ] A test that allocates without end, run as a shard runs its tests,
      fails within the cap instead of ending the runner (shown on a
      branch, its run linked in the completion notes).
- [ ] The diff and weekly shards run under the cap, and the baseline's
      tests pass under it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The branch run in step 4; no test stays in the repository.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
