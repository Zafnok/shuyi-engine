---
id: "3723"
title: "With answer: \"new\", the MCP session answers a changed scene as an RFC 6902 patch of its data"
type: feature
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3467"]
nick_input: none
completed:
---

# 3723 — With answer: "new", the MCP session answers a changed scene as an RFC 6902 patch of its data

## Context

3467 (done) gave the headless session `answer: "new"`: `step` and
`scene` leave the scene out with `scene_unchanged: true` when it is the
last one an answer carried, and answer it whole when anything changed
(`Carried::take_scene`, `crates/cli/src/mcp/news.rs`). A move of the hero
in Hello, Grid changes two numbers of the data (`/hero/y`, the foe's
place, `turn`), and the whole scene goes again: the map's text and every
cell of its data. 3467's ticket planned the patch and named it as its
split valve; its PR passed 2,000 lines, so the patch comes here. Vitric's
`render/describe` answers a diff since the last call (the analysis of
other engines, `docs/decisions.md` of 2026-11-28).

A first draft of `diff.rs` (with its unit and property tests) and of the
session's patch was in 3467's PR, its first commit (`24534a68`, "[3467]
The MCP session answers only what is new since the last answer"):
`git show 24534a68 -- crates/cli/src/contract/diff.rs
crates/cli/src/contract/diff/tests.rs` on the PR's head, or GitHub's view
of the PR's commits. Start from it.

## Nick input

None.

## Scope

**In:**
- **The patch:** `shuyi_cli::contract::diff::json_patch(before: &Value,
  after: &Value) -> Vec<PatchOp>` and `apply(value: &mut Value, patch:
  &[PatchOp]) -> Result<(), String>` (new `crates/cli/src/contract/diff.rs`):
  objects compared key by key, arrays index by index (a longer or shorter
  array adds or removes at its end, removes from the last index down),
  anything else replaced; keys escaped as RFC 6901 says (`~0`, `~1`).
  `PatchOp` is a closed enum of three variants (`add`, `remove`,
  `replace`; `tools/exhaustive.ron`, kind `closed`), serialized as RFC
  6902 objects (`#[serde(tag = "op", rename_all = "lowercase")]`).
- **In the answers:** `StepOutput` and `SessionSceneOutput`
  (`crates/cli/src/mcp.rs`) gain `scene_patch: Option<Vec<PatchOp>>` and
  `scene_text: Option<String>`, both left out when none. With `answer:
  "new"`, a scene on the same screen and of the same kind as the last one
  carried, whose data or text changed, is left out of `scene` and
  answered as `scene_patch` (the changes from the last scene's data) and
  `scene_text` (its text, only if it changed). Another screen or kind, a
  scene that appears or goes, stays whole as today. `Carried::take_scene`
  and `SceneNews` (`news.rs`) carry the two.
- The docs: `docs/contract.md` (*What is new since the last answer*: its
  scene bullet, and the line naming this ticket rewritten as what holds),
  the server's tool descriptions of `step` and `scene`, the `shuyi-test`
  skill (apply each patch, in order, to the data you hold), the book's
  *Tools for agents*. The schemas regenerated, their line in
  `versions.json` (additive fields: no break).

**Out (do not do):**
- A patch of anything but the scene's data (the text goes whole when it
  changed).
- A patch over the link: the link carries no scene until 3474.
- **Either order with 3473:** if 3473 is done, its `things` and
  `relations` (outside `data`, if they are) are patched as the data is;
  if not, nothing to do (3473's clause says it).

**Estimated size:** about 800 lines (code 250, tests 400, docs 150).

## Implementation steps

1. Read `crates/cli/src/mcp/news.rs` (`Carried::take_scene`), the
   session's answers in `crates/cli/src/mcp.rs`, and the draft in
   `24534a68`.
2. Add `diff.rs` and its tests (`pub mod diff;` in `contract.rs`).
3. Add the two fields and the patch in `take_scene`; set them in
   `host.rs`'s `step` and `scene`.
4. The integration test in `crates/cli/tests/it/mcp.rs`
   (`answer_only_whats_new`).
5. Schemas (`cargo shuyi schema --out crates/cli/schemas`), the
   `versions.json` line, `cargo xtask contract`; docs and skill.

## Acceptance criteria

- [ ] On Hello, Grid from `--stage --seed 0`, two one-tile moves with
      `answer: "new"`: the second answer has no `scene`, and its
      `scene_patch` holds `{"op": "replace", "path": "/hero/y", "value":
      7}`.
- [ ] Applying each answer's `scene_patch` to the data of the first
      answer, in order, gives the data a `scene` with `answer: "all"`
      answers (a test over 20 seeded steps).
- [ ] `cargo xtask contract` finds no break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `json_patch` (equal values; a key added, removed, replaced; a
  longer and a shorter array; keys with `/` and `~`; a change of kind at
  the root), `apply` refusing a change that names nothing, and a
  property test that applying the patch to `before` gives `after`
  (`proptest`, as the workspace uses it).
- Unit: `take_scene` patching on one screen, whole on another.
- Integration: the criteria above in `crates/cli/tests/it/mcp.rs`'s
  scripted client.
- Snapshot: the regenerated schemas.

## Completion notes
