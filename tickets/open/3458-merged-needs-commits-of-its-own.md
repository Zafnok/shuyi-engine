---
id: "3458"
title: trim-targets --merged never empties a worktree whose branch has no commits of its own
type: bug
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3458 — trim-targets --merged never empties a worktree whose branch has no commits of its own

## Context

- **The game ticket:** game#1274
  ([`tickets/open/1274-trim-idle-worktrees-and-seed-new-ones-with-the-engines-worktrees-module.md`](https://github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1274-trim-idle-worktrees-and-seed-new-ones-with-the-engines-worktrees-module.md)),
  which would replace the game's own `cargo xtask clean-merged-targets`
  with `cargo shuyi trim-targets --merged`, run at the start of every
  ticket. Nick held it until this ticket and 3457 are fixed.
- **The job in one sentence:** free the build folders of the worktrees
  whose work has landed, and never the one a session has just opened.
- **No friction review:** a bug found while running the command.
- **What goes wrong.** `worktrees::trim::merged` (ticket 3403, engine
  PR #460) counts a branch as merged when `git merge-base --is-ancestor
  refs/heads/<branch> <base>` succeeds. A branch made a moment ago from
  `origin/main`, with no commit of its own yet, is an ancestor of
  `origin/main`, so `--merged` empties its whole `target/`. A worktree
  made with `git worktree add -b <branch> <path> origin/main` is exactly
  that until its first commit, which may be hours away: the seed (3403)
  and the first build fill its `target/` first. On the game's machine on
  2026-11-28, `cargo shuyi trim-targets --merged --dry-run` run from the
  main checkout listed the worktree game#1274 was being worked in, its
  branch still at `origin/main` and its first build running: `merged:
  would delete all of target/ (1.8 GB)`. Today only the idle check stands
  in front of it, and with cargo 1.100 that check sees no build at all
  (3457). Even with 3457 fixed, a worktree a session opened and left
  waiting on a question for more than `--idle-days` loses its build.
- The game's command this replaces asked only `gh pr list --state merged
  --head <branch>`: a branch with no pull request is never merged.
- **The generic shape:** "merged" means the branch's own work landed:
  it has at least one commit that is not on the base it was made from,
  and that work is on `base` (an ancestor, as today) or in a merged pull
  request (as today).
- **An example from a game that isn't tactics:** any game on Shuyi
  worked by agents in parallel worktrees (a farming game with five
  sessions open) has fresh worktrees whose builds the trim run of a
  sixth would delete.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/worktrees/trim.rs`, `merged`: a branch with no commits
  of its own is never merged. "Its own": the tip is not the commit the
  branch was made at (the oldest entry of `git reflog show --format=%H
  refs/heads/<branch>`, the `branch: Created from` one), and, when the
  reflog is gone (`git reflog expire`, a clone), the tip is not an
  ancestor of `base` with `gh` saying no merged pull request has it as
  head. Pick the simplest rule that keeps both cases right and say it in
  the doc comment.
- The `--merged` text of `trim-targets --help`, the module's doc comment
  and `skills/shuyi-worktrees/SKILL.md`, step 4: "a branch with commits
  of its own merged into `origin/main`".
- No API change: `Options::merged` keeps its meaning and type.

**Out (do not do):**
- The build-dir layout (3457). **Either order with 3457:** each changes
  other functions of `trim.rs` (this one `merged`, 3457 the profile and
  build detection); the second to land merges with the first.
- Any change to the idle check or the lock check.

## Implementation steps

1. Write the failing test first in `crates/cli/src/worktrees/trim/tests.rs`:
   a repository with a second worktree on a new branch made from
   `main` with no commit, a `target/` in it, `merged: true`, `base:
   "main"`; the run keeps that `target/` and its line does not say
   `merged`.
2. Change `merged` as the Scope says.
3. Keep the existing merged tests passing: a branch with a commit fast-
   forwarded into `main` is still merged.
4. Update the help text, the doc comment and the skill.

## Acceptance criteria

- [ ] A worktree on a branch with no commits of its own keeps its
      `target/` under `--merged`, without asking `gh`.
- [ ] A worktree on a branch with commits that are on `base` is still
      emptied.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`trim/tests.rs`): the fresh branch kept; a branch with a merged
  commit emptied; a fresh branch whose reflog is expired kept.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
