---
id: "3567"
title: "tools/resources.ron names the shared registries, and cargo xtask tickets footprint predicts the files and registries a ticket will touch"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3567 — Shared resources as data, and a predicted footprint per ticket

## Context

The study of 2026-11-28 found that how often a file is touched is a poor
conflict signal (`docs/ROADMAP.md` is touched by 36% of PRs and conflicted in none of
141 pairs outside its index) while what kind of file it is predicts
well. When two concurrent PRs both touched one of these, it conflicted:
`crates/cli/schemas/versions.json` 8 of 8, `crates/cli/src/contract.rs`
7 of 8, `crates/assets/src/pack.rs` 7 of 9, the pinned snapshots in
`crates/assets/src/pack/snapshots/` 6 of 8. A rule that never runs two
tickets touching a registry, golden or snapshot together held back 12.6%
of pairs and caught 61% of real conflicts.

Tickets name only 34% of the files they end up touching. The blind spot
is what else must change: a template change moves `crates/cli` (P = 1.00
in the history), a run-gates skill change moves `crates/xtask` (0.85),
`skills/` moves `crates/cli` (0.76). Nick's "two tickets that mention
sprites" holds for nouns that name a shared format or registry (sprite
4.8 times the base rate, skin 3.1, schema 2.8) and fails for broad topics
(book, sound, map, mcp). Each word has small recall (at most 0.26), so a
word is a reason to hold a pair apart, never the whole prediction.

This ticket writes the vocabulary and the prediction. 3568 scores
pairs with it; 3570 doubts blockers with it.

## Nick input

None.

## Scope

**In:**
- **`tools/resources.ron`**, read with `ron` and `deny_unknown_fields`,
  next to `tools/layers.ron`. Each resource: `id`, `kind` (`Exclusive`,
  `Append`, `Ordinary(prior_permille)`), `paths` (globs), `words` (nouns
  that imply it), `implies` (other resources a change to it moves). Seeded
  with: `registry:contract-version` (`contract.rs`, `versions.json`,
  `docs/contract.md`), `registry:pack-version` (`pack.rs`,
  `crates/assets/src/pack/**`), `golden:formats`
  (`crates/assets/tests/golden/**`), `golden:template-plans`
  (`crates/cli/src/template/plans.golden`), `registry:api-listing`
  (`crates/xtask/src/api.rs`, `crates/xtask/src/api/**`),
  `registry:gates` (`.github/workflows/ci.yml`, `crates/xtask/src/gates.rs`,
  `.claude/skills/run-gates/**`), `registry:xtask-deps`
  (`crates/xtask/Cargo.toml`), `index:adr` (`docs/adr/README.md`),
  `index:roadmap` (`docs/ROADMAP.md`), and the knock-on areas as
  `Ordinary`: `skills/**`, `templates/shuyi-default/**`,
  `examples/hello-grid/**`, `site/**`. Each with its measured rate in a
  comment. Kinds as seeded: the two version registries, `api-listing`,
  `xtask-deps` and the pinned snapshots `Exclusive`; the two indexes
  `Append`; `golden:formats` `Ordinary(330)`, `golden:template-plans`
  `Ordinary(500)`, `registry:gates` `Ordinary(110)`.
- **`lift_words`** in `tools/resources.ron`: words with their measured
  lift in permille of the base rate and their support (seeded: `sprite`
  4800 over 13 pairs, `skin` 3100 over 16, `schema` 2800 over 18, `golden`
  2300 over 11, `contract` 2100 over 72, `pack` 2000 over 100), read by
  3568. A word in `lift_words` is never also a resource's `words`
  entry, so one word is not counted twice.
- **`cargo xtask tickets footprint NNNN [--json]`** in a new
  `crates/xtask/src/tickets/footprint.rs`: the union of
  1. paths named in the ticket (backticked or plain, existing files or
     folders; a named path that doesn't exist yet is kept as `planned`);
  2. crate names (`shuyi-x`) mapped to their folder from the workspace's
     `crates/*/Cargo.toml`; a planned crate kept as `planned`;
  3. skills named (`` `x` skill ``) mapped to `.claude/skills/x/` or
     `skills/x/`;
  4. resources whose paths match 1 to 3, whose `words` the text names
     (whole words, case folded, the template's boilerplate stripped), and
     what those resources `imply`;
  5. co-change: areas (the first two path segments) that changed with an
     area of 1 to 4 in the last 500 first-parent commits on `origin/main`,
     with P ≥ 0.5 and at least 3 commits;
  6. an optional `touches:` frontmatter list (globs and resource ids)
     written by the ticket's author, always included.
  Each entry carries its reason (`named`, `crate shuyi-x`, `word
  "sprite"`, `co-change with crates/cli (0.76, 19 commits)`, `touches`).
  The footprint also lists the `lift_words` the text names.
- **The lint:** `touches:` entries must be a glob that matches a tracked
  file, a folder, or a resource id in `tools/resources.ron`; every glob
  in `tools/resources.ron` matches at least one tracked file.
- A row in `docs/README.md` for `tools/resources.ron`; `tickets/README.md`
  documents `touches:`.

**Out (do not do):**
- Scoring pairs: 3568. Learned weights: 3571.
- Writing predicted footprints into ticket files: they are computed on
  demand, so a prediction never edits a tracked file.
- An LLM pass over the text: a later ticket, if the backtest of 3571
  shows the rules miss too much.
- A game's footprints: 3711.

**Estimated size:** about 1,300 lines (code 540, tests 520, data 90,
docs 150).

**Split:** past 1,000 lines, split off step 5 (co-change) into a new
ticket; this PR keeps the named paths, crates, skills, words and
`touches:`.

## Implementation steps

1. `tools/resources.ron` and its types in `footprint.rs`
   (`#[derive(Deserialize)] struct Resources { resources: Vec<Resource> }`).
2. The text pass: reuse `words` and `without_inline_code` patterns from
   `tickets.rs` where they fit; the ticket body after `## Context` only.
3. Crates from `crates/*/Cargo.toml` names; skills from the two skill
   folders.
4. Resources by path and word, then `implies`, to a fixed point.
5. Co-change from `git log --first-parent --name-only -n 500 origin/main`,
   counted by area; ties broken by name so output is stable.
6. `touches:` in `TicketFields` and the lint checks.
7. `main.rs`: the `tickets footprint` command and its usage line.
8. Docs.
9. Run it on ten open tickets; paste the output and a judgement of each
   in the completion notes.

## Acceptance criteria

- [ ] A ticket naming `crates/cli/src/contract.rs` gets
      `registry:contract-version` and its other two paths, with reasons.
- [ ] A ticket saying "sprite" lists the lift word `sprite`; one saying
      "book" gets nothing from that word.
- [ ] A word in both `lift_words` and a resource's `words` fails the
      lint, naming it.
- [ ] A planned crate (`shuyi-dialogue`) is listed as `planned
      crates/dialogue/`.
- [ ] A `touches:` entry matching nothing fails the lint, naming it.
- [ ] A glob in `tools/resources.ron` matching no tracked file fails.
- [ ] The output is the same, byte for byte, on two runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`footprint.rs`): each source of **In** on tickets written in the
  test; `implies` to a fixed point with a loop; boilerplate stripped;
  co-change counts on a made-up commit list.
- Integration: `tickets footprint` on a temporary repository with two
  crates and a resources file.

## Progress

- Started: branch renamed, build seeded; no live peer on an open engine ticket (Coordinated: no peers reachable). Next: step 1.
- Steps 1–7: `tools/resources.ron`, `footprint.rs` (text pass, crates, skills, resources, co-change, `touches:`), the lint in `ticket-lint`, the command in `main.rs`; 16 tests pass, `ticket-lint` ok. Next: step 8 (docs).

## Completion notes
