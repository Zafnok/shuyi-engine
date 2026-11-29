---
id: "3467"
title: "shuyi check-leaks: no workflow job with the private files caches target/ or uploads an artifact not allowed"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3443"]
nick_input: none
completed:
---

# 3467 — check-leaks' workflow half

## Context

- **Split off 3443** at its **Split:** point (past 900 lines, the
  workflow half with its reader and allow list goes to a new ticket).
  3443 made `shuyi check-leaks`, which fails on a tracked file quoting a
  line of the private scripts or a row of the private maps. This ticket
  adds the check's second half, on the workflows.
- **The game ticket:** game#1400
  (`github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1400-the-leak-check-on-the-engines.md`),
  from the game's engine-friction sweep game#1397 (row C1). The game's
  388-line `crates/xtask/src/workflow_guard.rs`, compiled for its tests
  only, is what this replaces. The game ticket is not a blocker.
- **The rule:** the `shuyi-private-files` skill's §6. A job that checks
  the private files out builds with them, so its builds embed them, and
  a fork's pull request can restore its base branch's caches and
  download any artifact of a public repository.
- **Today:** the engine's template test
  (`crates/cli/src/contract/new/tests.rs`, `private_files_leaks`) holds
  the template's own workflows to this rule, with `serde_norway`; no
  command holds a game's workflows to it.
- **The game's numbers (game 0198, game PR 917):** its `ci.yml` has a
  `deps-cache` job without the private checkout that saves the
  dependencies' `target/`, and its `test` and `bench` jobs restore it
  with `save-if: false`. That passes. An expression in `save-if` (`${{
  github.ref == 'refs/heads/main' }}`) doesn't, since it may be true; nor
  does `cache-workspace-crates: "false"` with `cache-all-crates:
  "false"`, which still saves `target/` and leans on rust-cache's
  cleaning, which misses folders such as `target/playdate/` and
  `target/doc/` (game ticket 0171).
- **The work is written:** the branch `t3467-check-leaks-workflow-half`
  (local to the session that split 3443, commit `00725810`) holds
  3443's code before the split, both halves, with this half's tests.
  Start from 3443's merged `main` and bring this half back from it, or
  write it again from this ticket.
- **An example from a game that isn't tactics:** a visual novel kept
  public for its code, its script private, whose release workflow
  uploads its packages: the allow list names them, and a CI job that
  caches its `target/` while building with the script fails.

## Nick input

None.

## Scope

**In:**
- `check-leaks` (`crates/cli/src/check_leaks.rs`) also reads every
  `.github/workflows/*.yml` (and `*.yaml`) of the project with
  `serde_norway`, and fails a job with a step whose `uses:` is the
  private files' action and a step that:
  - uses `Swatinem/rust-cache` without `cache-targets: false` or
    `save-if: false`;
  - caches a `target` folder with another cache step (`actions/cache`,
    `actions/cache/save`; `actions/cache/restore` saves nothing);
  - uploads an artifact (`actions/upload-artifact`,
    `actions/upload-pages-artifact`) the allow list doesn't name.
- `false` is the literal (a YAML boolean or the string), or the
  template's guard `${{ hashFiles('<the action>/action.yml') == '' }}`,
  false wherever the action is. A step whose `if:` holds that guard
  joined by `&&` (no `||`) never runs, and passes.
- Two new fields of `private_assets.leaks` (`Leaks`, already
  `#[non_exhaustive]` and defaulted; additive):
  - `uploads`: the allowed uploads, each `(workflow, job, artifact)`, a
    new `AllowedUpload` (plain, kind 1: listed in `tools/exhaustive.ron`).
    `artifact` is the step's `name:` or one of its `path:` lines, as
    written;
  - `action`: the private files' action as a step's `uses:` names it,
    default `./.github/actions/private-files` (the game's is
    `./.github/actions/private-assets`).
- The template's `private-files/shuyi.ron` allows its release's package
  (`export.yml`, job `export`, `package-${{ inputs.target }}`), and a
  test holds the template's workflows to the check with its rules.
- Each problem names the workflow, the job, the step's number and name.
- The skill's §6, the template's `private-files/AGENTS.md` and the book's
  quick start say the check reads the workflows too.

**Out (do not do):**
- The triggers (`pull_request_target`, `workflow_run`) and reusable
  workflows that pass the key: the template test checks those, and a
  called local workflow is read as its own file.
- Quoting what a step uploads, or reading its files.

**Estimated size:** about 650 lines (code 250, tests 350, docs 50).

## Implementation steps

1. Add `uploads` and `action` to `Leaks` (`crates/cli/src/project.rs`),
   and `AllowedUpload`; list it in `tools/exhaustive.ron` (plain).
2. In `crates/cli/src/check_leaks.rs`: `check_workflow(file, text,
   rules)` and `workflows(root, rules)`, then run them in `run` after
   the quotes, printing the count and each problem.
3. The template's `private-files/shuyi.ron` gets its allowed upload;
   refresh `crates/cli/src/template/plans.golden`
   (`SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`).
4. Docs: the skill's §6, the template's `AGENTS.md`, the quick start.

## Acceptance criteria

- [ ] A workflow job with the private files' action and a
      `Swatinem/rust-cache` step without `cache-targets: false` fails.
      The same job with it passes, with `save-if: false` instead passes,
      with `save-if` set to an expression or `true` fails, and an allowed
      upload passes.
- [ ] `cache-workspace-crates: "false"` with `cache-all-crates: "false"`
      fails; the template's `hashFiles` guard passes.
- [ ] The template's workflows pass with its `private-files/shuyi.ron`'s
      rules, and its export's two uploads fail without them.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated (`shuyi-private-files` §6), or the completion notes have a `Skills:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the rust-cache rules, another cache of `target`, an upload
  allowed by name, by path and not elsewhere, a step that never runs,
  the action from the rules, a workflow that isn't YAML, the template's
  workflows. Port the game's `workflow_guard.rs` cases.
- Integration (`crates/cli/tests/it/leaks.rs`): a job with the private
  files caching `target/` fails through the binary, and passes with
  `save-if: false`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
