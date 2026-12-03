---
id: "3596"
title: "cargo xtask tickets doubt tells two things of one name apart by where each ticket puts it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["3570"]
nick_input: none
completed:
---

# 3596 — One name, two things

## Context

3570's `cargo xtask tickets doubt` reports a ticket that names a
backticked name another open ticket's steps create, with no edge
between them. On `main` the day it landed it printed 21 doubts, and 6
held when checked by hand (its completion notes). Most of the misses were
one name meaning two things in two tickets: 2121's `Hex` grid against
1120's `Projection::Hex` and 2737's `Hex(turns)` move, 2730's
testimony `Meter` against 2330's and 3235's widget, 2375's
`GizmoRole::Alert` against 2760's `Alert(target)` state, 3060's
`crash::add_session` against 2633's accounts' `add_session`, and 2122's
`Curve`, 2712's `Patrol`, 2123's `max_steps` the same way.

The tickets often say where a name goes: the path before it in its span
(`crash::add_session`, `GizmoRole::Alert`, `Projection::Hex`), or the
crate or file the step adds it to. A use is of the created thing only
when that place can be the same.

## Nick input

None.

## Scope

**In:**
- In `crates/xtask/src/tickets/doubt.rs`, a created name keeps the
  qualifier its span gives it (`crash`, `GizmoRole`), and each use keeps
  its own. Two qualifiers that differ are two things: no kind 1 and no
  kind 2 between them. A bare one matches any.
- A use in a ticket whose predicted footprint (3567, without co-change)
  shares no crate with the creator's, and that names neither the
  creator's id nor its qualifier, is a different thing too.
- Run it on `main` again, check its doubts by hand, and put the share
  that held beside 3570's 6 of 21 in the completion notes.

**Out (do not do):**
- Kind 3 and kind 4: unchanged.
- Gating on it: 3570's **Out** still holds.

**Estimated size:** about 250 lines (code 90, tests 130, docs 30).

## Implementation steps

1. `doubt.rs`: `Open` keeps each created and named name's qualifier, and
   kinds 1 and 2 compare them.
2. The crate test over the two footprints.
3. Run it on `main`; check its doubts by hand; update the share in the
   `write-ticket` skill's line (*Check the dependency chain*).

## Acceptance criteria

- [ ] `Projection::Hex` in one ticket and an added `Hex` in another with
      `GridKind::Hex`'s qualifier are no doubt; a bare `Hex` use is.
- [ ] A use in a ticket sharing no crate with the creator, naming
      neither its id nor its qualifier, is no doubt.
- [ ] The completion notes give the share of `main`'s doubts that held.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`doubt/tests.rs`): each acceptance case on tickets written in
  the test, as 3570's are.

## Completion notes
