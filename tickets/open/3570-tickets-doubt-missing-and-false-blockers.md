---
id: "3570"
title: "cargo xtask tickets doubt reports blockers the tickets probably miss, pieces two tickets both plan, and blockers that may be false"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["3567"]
nick_input: none
completed:
---

# 3570 — Doubting the declared graph

## Context

The 2027 audit read 4,026 cross-ticket references with agents and found
82 missing blockers, 2 false ones and 8 pieces planned by two tickets.
Only a one-off audit found them. The `write-ticket` skill asks each
author to grep `tickets/open` for every type or function their steps
name (*Check the claims against the code*); this ticket makes that grep
a command anyone can run over the whole backlog. No product the study of
2026-11-28 found infers a missing edge or doubts a declared one.

## Nick input

None.

## Scope

**In:**
- `crates/xtask/src/tickets/doubt.rs` and `cargo xtask tickets doubt
  [--json]` over open tickets, reporting three kinds, each with its
  evidence:
  1. **Uses what another creates.** A ticket *creates* a backticked name
     when a step line says `new`, `add`, `adds`, `write` or `writes`
     before it, and `git grep -w` finds it in no tracked `.rs` file.
     Another ticket that names it, with no path to the creator through
     `blocked_by` and no *Either order with* clause naming it:
     `3561 uses `release_all`, which 3042 creates; no edge`.
  2. **Planned twice.** Two tickets that both create one name.
  3. **A blocker that may be false.** A open blocks B, and none of A's
     created names nor A's predicted paths (3567) appear in B's text or
     predicted footprint: `3561 waits on 3542 but names nothing it makes`.
- Warnings only, never an error: it is a doubt. Not part of a gate.
- The `write-ticket` skill's *Check the dependency chain* says to run it
  for the new ticket.
- **From 2925** (`docs/research/2925-skills-as-glue.md`, row 75), a fourth kind: **a second
  word for one thing.** A ticket that introduces a name for something
  the book's glossary already names, reported with the glossary's
  word.

**Out (do not do):**
- Editing any ticket it doubts: a session that agrees writes the edge in
  a ticket-only PR.
- Running it in CI as a gate: if its precision proves high, a later
  ticket may.

**Estimated size:** about 1,000 lines (code 420, tests 450, docs 130).

**Split:** past 900 lines, split off kind 3 into a new ticket.

## Implementation steps

1. `doubt.rs`: collect created and used names per ticket from the
   Implementation steps.
2. The existence check with one `git grep -w -l` per name, batched.
3. Reachability through `blocked_by` (transitive), and the clause check
   with `find_clauses` from `tickets.rs`.
4. Kind 3 with 3567's `predict` (`tickets::footprint::predict`, done;
   `footprint::read_repo` reads what it needs once for all the tickets).
5. `main.rs`; the skill line; `sync-agent-skills.ps1 -Check`.
6. Run it on `main`; check 20 of its findings by hand and put the count
   that held in the completion notes.

## Acceptance criteria

- [ ] On two tickets where one adds `` `foo_bar` `` and the other names
      it with no edge, kind 1 is reported; with the edge, nothing.
- [ ] A name that already exists in the code is never "created".
- [ ] Two tickets that both add one name are reported as kind 2.
- [ ] A blocker sharing nothing with its blocked ticket is kind 3.
- [ ] An *Either order with* clause between the two silences kind 1.
- [ ] The completion notes give the share of 20 checked findings that held.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`doubt.rs`): each acceptance case on tickets written in the test,
  with the existence check given as a fixed set.

## Progress

- Steps 1–6 done: `doubt.rs`, `main.rs`, the skill line, the docs; run on `main` (21 doubts, 6 held). Next: follow-up ticket, notes, gates.

## Completion notes
