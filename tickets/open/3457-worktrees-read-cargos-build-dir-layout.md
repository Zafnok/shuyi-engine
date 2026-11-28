---
id: "3457"
title: trim-targets and seed-target read the build-dir layout cargo 1.100 builds in
type: bug
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3457 — trim-targets and seed-target read the build-dir layout cargo 1.100 builds in

## Context

- **The game ticket:** game#1274
  ([`tickets/open/1274-trim-idle-worktrees-and-seed-new-ones-with-the-engines-worktrees-module.md`](https://github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1274-trim-idle-worktrees-and-seed-new-ones-with-the-engines-worktrees-module.md)),
  which would seed every new worktree with `cargo shuyi seed-target` and
  trim the others with `cargo shuyi trim-targets`. Nick held it until
  this ticket and 3458 are fixed.
- **The job in one sentence:** start a new worktree's build from a warm
  one, and free the caches of idle ones, on the Rust the engine pins.
- **No friction review:** a bug found while running the commands.
- **What changed.** `worktrees::trim` (tickets 2076, 2092) and
  `worktrees::seed` (2078), public since 3403 (engine PR #460,
  2026-11-16), read cargo's old layout of a profile folder:
  `target/debug/deps/`, `target/debug/.fingerprint/<unit>/` and
  `target/debug/build/<package>-<hash>/`. The pinned Rust is now 1.100.0
  (`rust-toolchain.toml`), and its cargo builds a profile folder in the
  new build-dir layout: `target/debug/build/<package>/<hash>/fingerprint/`
  and `.../out/` (the `.rlib`, `.rmeta` and `.d` files), with no `deps/`
  or `.fingerprint/`. `incremental/` and the `.cargo-*lock` files are
  still in `target/debug/`. On the game's machine every worktree built
  since about 2026-11-18 is in the new layout; older files of the old
  layout stay beside it, unread.
- **What goes wrong, seen on the game's machine on 2026-11-28:**
  - `profile_dirs` finds a profile folder by its `.fingerprint/`, so it
    finds none. `cargo shuyi trim-targets --dry-run` printed `idle
    (never built)` for all 115 worktrees, including ones built that
    hour, and `nothing to delete` for each that wasn't merged: the trim
    frees nothing. `last_build` and `locked` read the profile folders it
    didn't find, so a worktree whose build was running at that moment
    read as idle and unlocked too, and `--merged` would have emptied it
    (3458 has the other half of that).
  - `seed-target --into` a new worktree from the main checkout:
    `linked 2222 files (19012 MiB), copied 6686 files (25 MiB)`, all from
    the main checkout's old `deps/`, `.fingerprint/` and
    `build/<package>-<hash>/` (dated 2026-10-21 to 2026-11-18). The first
    `cargo test --workspace` in the new worktree then compiled 69
    third-party crates (`once_cell`, `syn`, `proptest`, `macroquad`, …)
    into `build/<package>/<hash>/`. The seed saved nothing, and the links
    hold 19 GB of an old build alive in each seeded worktree.
  - `--stale-hashes` (2092) reads `deps/`, which no longer grows.
- **The generic shape:** the two commands read the layout the pinned
  cargo builds in, and still read the old one (a `target/` built by an
  older cargo, or a game that pins one).
- **An example from a game that isn't tactics:** every game on Shuyi
  with more than one worktree, which is every game worked by agents.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/worktrees/trim.rs`: a profile folder is one with a
  `.fingerprint/` (old) or a `build/<package>/<hash>/fingerprint/` (new).
  `last_build` reads the newest file of either kind of fingerprint
  folder; `locked` and `incremental_dirs` then work unchanged.
- `crates/cli/src/worktrees/trim/stale.rs`: the older hashes of a
  package in the new layout are its `build/<package>/<hash>/` folders
  that no build read in `idle_days`, keeping the newest-read one, as
  `deps/` does today; the old `deps/` rule stays for an old `target/`.
- `crates/cli/src/worktrees/seed.rs`: seed the new layout:
  `build/<package>/<hash>/out/` of a third-party unit hard-linked, its
  `fingerprint/` copied (the same rename-into-place rule as today, so a
  unit is never fresh with half a fingerprint), the units of path
  packages left out as today. A donor with both layouts seeds both, or
  only the new one: decide, and say it in the module's doc comment.
  `FOLDERS` and `LINKED` gain the new names.
- The seed's report counts the same things; `trim-targets --help`,
  `seed-target --help`, the module doc comments and
  `skills/shuyi-worktrees/SKILL.md` ("Where it looks") name the new
  layout.
- No API break: the public items keep their names and types; a new
  public const is additive (ADR-0039).

**Out (do not do):**
- `--merged` deciding that a fresh branch is merged (3458). **Either
  order with 3458:** they change different functions of `trim.rs`; the
  second to land merges with the first.
- A test that builds a real target with the pinned cargo, and the
  `bump-rust` step that names it: 3555. **Either order with 3555:** if
  3555 is done, its test `a_target_built_by_the_pinned_cargo_is_found`
  is in `trim/tests.rs` under `#[ignore]`: take the `ignore` off in this
  PR, and it must pass (it also covers step 4's check); if not, nothing
  to do (3555 lands the test passing).
- Moving the pinned Rust back, or setting an `unstable`/`build-dir`
  option to keep the old layout.
- Deleting a worktree's old-layout files as such (a future
  `--stale-hashes` run frees them once they are idle).

**Estimated size:** about 1,200 lines (code 450, tests 600, docs 150).

**Split:** past 900 lines, split off the seed (steps 5–7) into a new
ticket and land the trim first.

## Implementation steps

1. Write the failing tests first: in `trim/tests.rs`, a fixture
   worktree whose `target/debug/` has only
   `build/<package>/<hash>/fingerprint/` and `out/` and an
   `incremental/`; the trim finds its profile, its last build, and
   deletes `incremental/` when idle; a fresh mtime is "built N hours
   ago, left alone"; a held `.cargo-lock` is "a build running".
2. `profile_dirs` and `last_build` in `trim.rs` as the Scope says.
3. A stale-hash test for the new layout in `trim/stale/`, then the
   change in `stale.rs`.
4. Run the trim on a real new-layout `target/` (build this repository
   with the pinned Rust, `--dry-run` from a second worktree) and check
   the line names the right age and size.
5. In `seed/tests.rs`, a donor with a new-layout `target/debug/`: the
   seed links `out/` files, copies `fingerprint/`, leaves path packages
   out, and a following `cargo build` in the new worktree compiles only
   the path packages (the existing real-cargo test, if there is one,
   moves to the new layout).
6. The seed in `seed.rs`.
7. Help texts, doc comments, the skill.

## Acceptance criteria

- [ ] On a `target/` built by the pinned cargo, `trim-targets --dry-run`
      reports each worktree's real last build, keeps one built within
      `--idle-days`, reports a running build, and lists the
      `incremental/` it would delete.
- [ ] A worktree seeded from a new-layout donor compiles no third-party
      crate on its first build (`cargo build -v` shows `Fresh` for them).
- [ ] An old-layout `target/` is still trimmed and seeded as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`trim/tests.rs`, `trim/stale/`, `seed/tests.rs`): both layouts,
  idle and fresh, locked and unlocked, the seed's link and copy rules.
- Integration: a real cargo build of a small fixture crate seeded and
  rebuilt, as far as the existing tests already do one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
