---
id: "3461"
title: seed-target seeds the build-dir layout cargo 1.100 builds in
type: bug
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3457"]
nick_input: none
completed:
---

# 3461 — seed-target seeds the build-dir layout cargo 1.100 builds in

## Context

- **Split from 3457** at its **Split:** line (past 900 lines, the seed
  goes to a ticket of its own). 3457 made `trim-targets` read both of
  cargo's layouts, with the module `crates/cli/src/worktrees/layout.rs`
  that tells them apart; this ticket is its steps 5 to 7 for the seed.
- **The game ticket:** game#1274 seeds every new worktree with `cargo
  shuyi seed-target`. Nick held it until 3457 and 3458 are fixed; this
  half of 3457 is needed too.
- **What goes wrong:** `worktrees::seed` (2078) seeds `target/debug/`'s
  `deps/`, `build/` and `.fingerprint/`, the old layout. The pinned Rust
  1.100 builds in the build-dir layout, `build/<package>/<hash>/` with
  `fingerprint/`, `out/` and a build script's `run/`. On the game's
  machine on 2026-11-28 the seed linked 19 GB of the main checkout's old
  files (dated before 2026-11-18), and the first `cargo test --workspace`
  in the new worktree then compiled 69 third-party crates.
- **The code is written** (2026-11-28, in the session of 3457) on the
  branch `t3461-seed-target-build-dir-layout`, stacked on 3457's: the
  seed, its tests, the help texts and the docs below. Checked by hand
  then: seeded from the main checkout, `linked 204 files (228 MiB)`
  instead of 19 GB; a worktree seeded from one that had run `cargo build
  --bin xtask -p xtask -p shuyi-cli --bin shuyi` and then built the same
  thing compiled only the workspace's crates, its other 87 units Fresh.
- **An example from a game that isn't tactics:** every game on Shuyi
  with more than one worktree.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/worktrees/seed.rs`: seed only the layout the donor was
  last built in (its newest fingerprint's, a new
  `layout::built_in_build_dir`): in the build-dir layout, each
  third-party unit `build/<package>/<hash>/`, its `out/` files of
  `LINKED` hard-linked and the rest copied, written under
  `<hash>.seeding` and renamed into place whole; a build script's
  `run/stdout` and `run/root-output` get the new root; a path package's
  `build/<package>/` left out whole (`Report::rebuilt` names
  `<package>/<hash>`); a unit the new worktree already has kept whole.
  In the old layout, as before, the build-dir layout's package folders
  left out. The volume probe also finds a linked file in a unit's
  `out/`.
- A new public const `seed::UNIT_FOLDERS` (`fingerprint`, `out`, `run`),
  additive (ADR-0039); `FOLDERS` and `LINKED` keep their types.
- `seed-target --help`, `cargo xtask seed-target`'s help,
  `docs/contract.md`, the `run-gates` skill's seed paragraph and
  `skills/shuyi-worktrees/SKILL.md` ("Where it looks") say which layout
  is seeded.

**Out (do not do):**
- The trim (3457, done).
- Seeding both layouts from a donor that holds both: the old files are
  ones the pinned cargo never reads.

**Estimated size:** about 520 lines (code 220, tests 280, docs 20).

## Implementation steps

1. Merge `main` into the branch `t3461-seed-target-build-dir-layout`
   once 3457 is merged, and read its diff against `main`.
2. Run the seed's tests (`cargo test -p shuyi-cli --lib worktrees`).
3. Check it by hand again: seed a new worktree from the main checkout,
   then `cargo build -v` there of what the main checkout last built.

## Acceptance criteria

- [ ] A worktree seeded from a build-dir donor compiles no third-party
      crate the donor built, on its first build of the same units
      (`cargo build -v` shows `Fresh` for them).
- [ ] An old-layout donor is still seeded as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`seed/tests.rs`): a build-dir donor's links and copies, its
  path packages left out, its run's root rewritten and times kept, a
  partly built target, and a donor last built by an older cargo.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
