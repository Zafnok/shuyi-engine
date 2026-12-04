---
id: "3757"
title: "Shuyi Crew's repository exists in Ibasho's organization, Nick's like the engine, MIT OR Apache-2.0, with a light process, a seed that builds, the studio mod's folder and its own first tickets"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 3757 — Shuyi Crew's repository exists, with a light process and its first tickets

## Context

Nick decided on 2026-12-03 (`docs/decisions.md`, *the orchestrator and
the studio's mod leave the engine, as Shuyi Crew and Shuyi Studio*):
one new repository for now, `ibasho-corp/shuyi-crew`, holding the
orchestrator (Shuyi Crew) and the harness mod (Shuyi Studio, in
`studio/`, which gets its own repository later). "Ibasho corp org, with
readme / IP assignment / license like Shuyi Engine (given to me the
individual)", MIT OR Apache-2.0, public, free.

3756 records the placement in an ADR and guards the engine; 3758 moves
the studio's tickets there. This ticket makes the repository they move
into, so it can run in parallel with 3756.

What "low friction" means here (the design review of 2026-12-03): Shuyi
Crew gets the engine's habits that cost nothing (tickets, one ticket =
one branch = one PR, licenses, fmt, clippy, tests, cargo-deny) and none
of its heavy gates (no Sonar, mutants, coverage, docs map or API gate
until one of its own tickets shows the need).

## Nick input

**Setup** (about two minutes, before the agent starts):

1. Open `https://github.com/organizations/ibasho-corp/repositories/new`.
2. Repository name: `shuyi-crew`. Description: "Shuyi Crew: run many
   agent sessions on one repository's tickets at once, and Shuyi
   Studio, the mod that makes a harness its one pane." Choose
   **Public**. Leave "Add a README", ".gitignore" and "license" all
   unticked (the agent's first commit adds them).
3. Click **Create repository**, and tell the session it's done.
4. Optional, to hold the crate names: when the agent has prepared the
   `0.0.0` placeholder crates `shuyi-crew` and `shuyi-crew-plan` (as
   for earlier names), publish them with your publish-new token.

## Scope

**In** (all in `ibasho-corp/shuyi-crew`, pushed as its first commit
straight to `main`, which is empty; later changes there go by PR):
- `LICENSE-MIT` (Copyright (c) 2026 Nick Wentz) and `LICENSE-APACHE`,
  copied from the engine.
- `README.md`: what Shuyi Crew and Shuyi Studio are (one paragraph
  each, from the decision), its status (nothing works yet), the
  license part, and *Who owns it* and *The name* as in the engine's
  `README.md` (Nick's personally, hosted in Ibasho Corp.'s organization
  for convenience only; "Shuyi" isn't covered by the licenses).
- `AGENTS.md` and a `CLAUDE.md` that imports it, short:
  - one ticket = one branch = one PR; no unticketed work; parked stays
    parked; Nick decides the product; the agent decides the technical;
  - **it knows no game and no engine:** no dependency on any engine
    crate, no parsing of `shuyi.ron`, Rust or asset files; a project is
    reached only through the commands its config names;
  - its state lives under `refs/shuyi-crew/*` and
    `<git common dir>/shuyi-crew/`, never under `refs/shuyi/*` or
    `<git common dir>/shuyi/` (the engine's);
  - **Shuyi Studio fails open:** in a repository without Shuyi Crew's
    config file, every hook of the mod exits 0 and does nothing, so a
    broken mod can never stall a session on another project;
  - the engine's rules 7 (licenses), 11 (no bare `@word` on GitHub),
    12 (no PRs or issues on other people's projects) and 14 (a fixed
    problem stays fixed) carry over word for word;
  - ids: its own tickets are `0001` and up; the tickets moved from the
    engine keep their 37xx numbers; an engine ticket is
    `engine#NNNN`, the game's `game#NNNN`. An `engine#` id may be a
    blocker here; a `crew#` id is never one in the engine.
- `tickets/README.md`, `tickets/TEMPLATE.md` (the engine's frontmatter
  and sections, the engine-only boxes removed), `tickets/open/`,
  `tickets/done/`, and two short skills of its own in `.claude/skills/`:
  `work-ticket` and `write-ticket`, a page each. The seed's
  `work-ticket` is the working selection until 0001 and the planner
  exist, so it holds blocked work itself: its first step picks only a
  ticket whose every `blocked_by` id is done, and an `engine#NNNN` is
  done when the engine's `main` has it in `tickets/done/` (`gh api
  repos/ibasho-corp/shuyi-engine/contents/tickets/done --jq
  '.[].name'`); unable to check, it doesn't start the ticket.
- A Cargo workspace with the engine's pinned Rust (`rust-toolchain.toml`,
  the same version) and two crates that build and test:
  - `crates/shuyi-crew-plan`: the pure planner's crate, empty but for
    its crate docs (pure: no I/O, no clock, no floats, as ADR-0187 §2),
    and that purity checked from the start, by the compiler where it
    can be (the moved tickets' checks lean on it, 3758):
    - `#![no_std]` with `extern crate alloc`, so `std::fs`, `std::net`,
      `std::process`, `std::env` and `std::time` don't exist in it;
    - `#![deny(clippy::float_arithmetic)]` in its `src/lib.rs`, which
      catches float arithmetic whose type is inferred;
    - `f32` and `f64` in `disallowed-types` of a `clippy.toml` beside
      it, which catches a float written as a type;
    - a test of its own (`crates/shuyi-crew-plan/tests/no_floats.rs`)
      that reads every file of its `src/` and fails on a float literal
      (`1.5`, `1e3`, `2f64`) or an `f32`/`f64` token outside comments,
      which catches a float whose type is inferred and never used in
      arithmetic (`let w = 1.5; w > 1.0`);
    - CI builds it for a target without `std` (as the engine's no-std
      build does), so a `std` dependency can't bring the clock back;
  - `crates/shuyi-crew`: the program, printing its version and `--help`.
- `studio/README.md`: what Shuyi Studio will be, that its research is
  3721 (moved here by 3758), and that it fails open.
- The config file's name and first schema, as a page in `docs/`:
  `shuyi-crew.ron` at a project's root, naming the commands that list
  items, a footprint, conflicts, doubts, a new id, and the checks to
  run before landing. Its example is the engine's profile, with the
  engine's real commands today (`cargo xtask tickets footprint {id}
  --json`, `cargo xtask tickets conflicts {ids} --json`, `cargo xtask
  tickets doubt`, `cargo xtask next-id ticket {block}`, `cargo xtask
  gates --fast`). Nothing reads it yet.
- CI (`.github/workflows/ci.yml`, actions pinned by hash as in the
  engine): fmt, clippy, tests, and `cargo deny` with the engine's
  license allow-list and a ban on every crate of the engine (the
  workspace's `shuyi`, `shuyi-*` crate names from
  `ibasho-corp/shuyi-engine`'s `Cargo.toml` members, listed by name).
- Its first tickets, in its own `0001` block (written in its
  `tickets/open/`, each in the engine's ticket form):
  - **0001** a ticket lint of its own (frontmatter, `blocked_by` ids
    known; `engine#` ids checked against the engine's open and done
    tickets on GitHub, a warning when offline);
  - **0002** Shuyi Crew reads `shuyi-crew.ron` and runs its commands,
    with a nightly scheduled CI job that plans the engine's `main`
    through the engine's profile, red only in Shuyi Crew's CI;
  - **0003** the run's agent cap, the lower of the user's agent count
    and what the machine can build at once (the cap half of engine
    3733);
  - **0004** Parked: Shuyi Studio moves from `studio/` to its own
    repository, `ibasho-corp/shuyi-studio`, when its release cadence or
    its contributors pull apart from Shuyi Crew's (Nick's "later would
    like to see them get their own repos");
  - **0005** the first release on crates.io.
  The moved tickets (3758) then come in on top of these.

**Out (do not do):**
- Anything in the engine repository but this ticket's own move to
  `done/`: the ADR, the lint and the guard are 3756; moving the
  tickets is 3758.
- The planner, the journal or any working command: those are the moved
  tickets (3701 onward), worked in Shuyi Crew's repository.
- The engine's heavy gates in Shuyi Crew's CI.
- A Claude Code plugin manifest or hooks for the mod: 3721's research
  comes first.
- Listing the mod in anyone else's plugin marketplace (rule 12).
- Creating the repository on Nick's behalf: Nick creates it (*Nick
  input*).

## Implementation steps

1. Wait for Nick's "done", then check `gh api
   repos/ibasho-corp/shuyi-crew --jq '.visibility, .size'` says
   `public` and `0`.
2. Build the seed in a scratch folder outside this repository (the
   session's scratchpad), from the *In* list. Copy the license files
   and the toolchain file from the engine; write the rest.
3. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo deny check` pass in the seed.
4. Commit as Nick's git user, push to `main` of
   `ibasho-corp/shuyi-crew`, and wait for its CI to pass.
5. Prepare the `0.0.0` placeholder crates (the engine's process for a
   held name) and hand them to Nick, if he wants the names held.
6. In the engine: move this ticket to `done/` with completion notes
   naming the seed commit's hash.

## Acceptance criteria

- [ ] `ibasho-corp/shuyi-crew` is public, and its `main` holds both
      license files, the README with *Who owns it* naming Nick, and
      `AGENTS.md` with the rules in *In*.
- [ ] Its CI's first run on `main` passes (link in the completion
      notes).
- [ ] `cargo deny check` fails in a scratch copy where
      `crates/shuyi-crew/Cargo.toml` depends on `shuyi-core`
      (command and output in the completion notes), so the ban holds.
- [ ] Its `tickets/open/` holds 0001–0005, and 0004 is parked.
- [ ] In scratch copies of `shuyi-crew-plan`, each of these fails:
      `std::time::Instant::now()` and `std::fs::read("x")` (no `std`:
      a build error), `let x = 1.5; x * 2.0` (clippy's
      `float_arithmetic`), a field of type `f64` (clippy's
      `disallowed-types`), and `let w = 1.5; w > 1.0` (the `no_floats`
      test). Output in the completion notes.
- [ ] `docs/` holds the `shuyi-crew.ron` page with the engine's
      profile as its example, using commands that exist in the engine
      today.
- [ ] The engine's `cargo xtask gates --fast` still passes on this
      ticket's PR (only the ticket moves).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- In Shuyi Crew: each crate has one test that runs (the program's
  `--help` exits 0), so CI's test step tests something.
- In Shuyi Crew: the `cargo deny` ban, checked by hand once (above).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
