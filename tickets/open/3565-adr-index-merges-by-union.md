---
id: "3565"
title: "The ADR index merges by union, so two PRs that each add an ADR row no longer conflict"
type: infra
milestone: MVP
tier: 1
model: haiku-4.5 / gpt-6-luna
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3565 — The ADR index merges by union

## Context

The study of 2026-11-28 replayed 762 concurrent ticket PR pairs with
`git merge-tree`. 120 conflicted, and 66 of them conflicted only in
`docs/adr/README.md`, where each new ADR appends a row. A union merge
(`merge=union` in `.gitattributes`, built into git) keeps both sides'
lines, which is right for an append-only list. A duplicate number that a
union would let through is still caught by `duplicate_adrs` and
`check_adr_numbers` in `crates/xtask/src/ids.rs`.

3516 plans a generated index (*A generated index*); two PRs that each
generate a row still touch the same lines, so the union stays useful
after it.

**Either order with 3516:** if 3516 is done, keep the union line and add
a test that two generated rows merge and regenerate to the same index;
if not, nothing to do (3516 keeps the line, its clause says so).

## Nick input

None.

## Scope

**In:**
- `.gitattributes`: `docs/adr/README.md merge=union`, with a comment
  saying why and that the ADR checks still catch a doubled number.
- A test that a local merge and `git merge-tree --write-tree` both honour
  it.
- Check, once, whether GitHub's own mergeability check honours it (open a
  draft PR pair by hand or read GitHub's docs on the day); write the
  answer in the completion notes and in `docs/README.md`'s row for the
  ADR index.

**Out (do not do):**
- `docs/ROADMAP.md`: it is edited in place, not only appended, so a union
  could keep two versions of one row. Its marks are 3514's.
- `tools/unestimated-tickets.txt`: lines are removed from it.
- Generating the index: 3516.

## Implementation steps

1. Add the line to `.gitattributes`.
2. A test in `crates/xtask/src/ids.rs`'s module: build a temporary
   repository with that `.gitattributes` and an index, two branches each
   appending a row, and assert that `git merge-tree --write-tree` exits 0
   and the result holds both rows.
3. The GitHub check of **In**; the docs line.

## Acceptance criteria

- [ ] Two branches that each append a row to `docs/adr/README.md` merge
      without a conflict in the test.
- [ ] Two rows with one number still fail `check_adr_numbers`.
- [ ] The completion notes say whether GitHub's merge honours the union.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the merge test of step 2, in a temporary folder.

## Completion notes
