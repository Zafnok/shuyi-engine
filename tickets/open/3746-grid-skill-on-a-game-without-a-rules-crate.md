---
id: "3746"
title: "The shuyi-stage-grid skill says how a game made from blank gets its rules, without copying another template's crate"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3746 — The grid skill on a game made from blank

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 3)
asked a fresh agent to turn a `blank` game into a box-pushing puzzle. The
`shuyi-stage-grid` skill it read (`skills/shuyi-stage-grid/SKILL.md`)
starts with "Change the rules first, with a unit test, in
`crates/rules`", but a `blank` game has no `crates/rules`, and nothing
says how to get one: `shuyi add` turns on modules only, and the template's
parts are picked once, by `shuyi new`.

So the agent ran `shuyi new ref-grid --template grid` in a scratch folder
and copied its rules crate by hand: `Cargo.toml`, `clippy.toml`,
`AGENTS.md`, `tests/layers.rs` and the playtest workflow, about 225 lines
of the 2,738 its game added. The book's own box pusher keeps its rules in
the game crate (`site/tutorial/10-ship/crates/game/src/rules.rs`), so
either way works; the skill names only one, and the one a blank game
can't reach.

Friction, not a break: copying worked.

## Nick input

`None.`

## Scope

**In:**
- The skill's *Steps* say what to do when the game has no
  `crates/rules`: keep the rules in a module of the game crate, as the
  book's box pusher does (and link it), or start the pure crate from the
  grid template's files, naming which and what the layers test checks.
  Choose one as the default and say why in a sentence.
- If the pure crate is the default, the template's grid part gives a
  way to add it to an existing game (a `shuyi new --into`-style option or
  a documented `shuyi new` of only that part); otherwise the skill says
  not to.
- The skill's worked example still runs (`cargo xtask check-skills`).

**Out (do not do):**
- Adding parts after `shuyi new` in general (a bigger design).
- Changing the `blank` template.

## Implementation steps

1. Read the skill's steps and the book's box-pusher chapters on rules.
2. Write the case into the skill; link the book's page by its
   `shuyi://learn/…` URI and its site URL.
3. Run `cargo xtask check-skills`.

## Acceptance criteria

- [ ] `shuyi-stage-grid` says what a game without `crates/rules` does,
      with a link to an example of it.
- [ ] The skill pack (`skills/`) is updated (`cargo xtask docs-rules`, 3534).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The skills' examples (`cargo xtask check-skills`) pass.

## Completion notes
