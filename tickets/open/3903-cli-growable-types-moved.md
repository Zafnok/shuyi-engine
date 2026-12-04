---
id: "3903"
title: "Before the first release, shuyi-cli's growable types outside the contract are under ADR-0039: its `open` types moved or argued"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3556"]
nick_input: none
completed:
---

# 3903 — Before the first release, shuyi-cli's growable types outside the contract are under ADR-0039: its `open` types moved or argued

## Context

3556 (done) did ADR-0195's first part: the constructor check reads
`Result<Self, _>`, `Option<Self>` and `private` types, the deprecated
aliases are gone, and the errors, outputs, events and problems and the
contract's answers moved under ADR-0039. It split the rest one crate a
ticket, as its **Split** said, at 1,500 counted lines: this ticket is
`shuyi-cli`'s, outside `shuyi_cli::contract` (3556 moved the contract's answers).

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
(amending ADR-0039's *When*): before a crate's first release, every
exhaustive public struct and enum is either **moved** under ADR-0039
(`#[non_exhaustive]` and a constructor that takes no two neighbouring
numbers, ADR-0151; or private fields with `#[must_use]` setters, kind 8)
or **argued** (`plain`, `closed` or `private` in `tools/exhaustive.ron`,
with a `//` comment above its line saying why it can't grow, in words a
reader can check). Nick's decision of 2026-11-14 (*no run of breaking
versions after the MVP*, quoted in 2005's Context) is why: each type
that ships exhaustive and grows later is a major version.

**The open types**, as `tools/exhaustive.ron` lists them under `open`
when 3556 merged: 57 paths, 55 names:

`Against`, `Agent`, `Answer`, `Answered`, `Applied`, `Atlas`,
`BitmapFont`, `Build`, `BuildInputs`, `Catalog`, `CheckKeys`,
`CheckText`, `Choice`, `Concerns`, `Credited`, `Dirs`, `EngineFile`,
`Entry`, `ExportCx`, `ExposedEntry`, `ExposedFile`, `ExposureReport`,
`FileKind`, `Finding`, `FindingKind`, `FontAtlas`, `FramePngCell`,
`Frontmatter`, `GameProgram`, `GlyphTile`, `GlyphTiles`,
`Identity`, `Job`, `Machine`, `ModuleCrate`, `Node`, `Options`, `Pack`,
`Planned`, `Question`, `Reply`, `Request`, `RunCx`,
`Searched`, `Skill`, `SkillCopy`, `StartOption`, `Step`,
`TargetSetting`, `Template`, `Tools`, `Unwanted`, `Violation`, `Web`,
`WideFont`. `Finding` here is `shuyi_cli::export::disclosure::Finding`,
not the contract's (3556 moved that one).

Read the list again from the file when you start: a PR that grew a type
in between moved it already.

**What the game names** (3556's search, 2026-12-03): the game's tools
(`crates/tools/src/skirmish.rs`, `crates/tools/src/game_tools.rs` and
its tests) implement `GameTools` and call the contract's operations;
which of this list they build or match is this ticket's first search.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- Every `open` type of `shuyi-cli`, at each of its paths, moved or argued
  (ADR-0195), the errors and the answers first if any are left.
- Each constructor added follows ADR-0151, and each name is US-spelled
  (ADR-0170, `cargo xtask api-text --check`).
- The book's chapter on public types and `skills/`' text on building
  engine types, where they show a type built by literal that now has a
  constructor (the `document` skill).

**Out (do not do):**

- The engine's own `_` arms beyond what the build needs: 2097.
- Splitting `shuyi-cli` into a contract crate: 3517.
- Traits (ADR-0039 kind 7) and struct-like enum variants (kind 6's last
  sentence).
- Pruning duplicate re-export paths: each path is moved or argued as it
  is.

**Estimated size:** about 1,600 lines (code 750, tests 450, data 200, docs 200), counted from the steps and doubled.

**Split:** past 1,500 lines, finish the module in progress and open the PR; split the modules not yet done into a new ticket, `blocked_by` this one, milestone MVP, added to 2005's `blocked_by`.

## Implementation steps

1. For each name, at each of its paths: grep `tickets/open`
   (`grep -rnw '<Name>' tickets/open`): a ticket that adds a field or a
   variant now adds it to a `#[non_exhaustive]` type, and needs no change.
2. Decide moved or argued, by ADR-0039's kinds: a view, a config, an
   input, a report or a kind of thing grows; a value whose fields are its
   whole meaning, or a closed set, may be argued. Argue a type only with a
   reason a reader can check.
3. A moved type: `#[non_exhaustive]`, and a constructor when another crate,
   a template, an example, a snippet, a skill or a game builds it (ADR-0039
   kinds 2 to 4; ADR-0151 for its arguments, which `cargo xtask api`
   checks against `tools/constructors.ron`). Fix each literal and each
   exhaustive match in other crates, `templates/`, `examples/`,
   `site/snippets` and `skills/`, adding only the `_` arms the build needs
   (2097 checks the engine's own arms after the MVP).
4. Take each moved path out of the crate's `open` list, and move each
   argued one to its kind with its comment. At the end the crate's
   `open` list is gone.
5. Write a `Breaking:` line and a `migration` block for every break of
   the public API a moved type makes, whether or not the game uses it
   today (one line per crate where one sentence covers them, as
   `tickets/README.md` allows). Then search the game at the pin the PR
   sees (`gh search code --repo ibasho-corp/visions-of-shuyi '<Name>'`,
   or a checkout's `git grep` at `origin/main`): each literal, each
   struct pattern without `..` (in a `let`, or an arm of a match that has
   a `_` arm too), and each match of a moved enum without a `_` arm, it
   writes is a `find` of its block. Code that still compiles after the
   move (a value built by a function, a pattern with `..`) is none.

## Acceptance criteria

- [ ] `shuyi-cli` has no `open` list in `tools/exhaustive.ron`.
- [ ] Each type that left `open` for `plain`, `closed` or `private` has a
      `//` comment above its line saying why.
- [ ] Each moved type a game builds has a unit test building it through
      its constructor (so its mutants die).
- [ ] Completion notes: a `Breaking:` line with a `migration` block for
      each break a moved type makes, the game's literals and matches as
      its `find`s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: one test per moved type that a game builds, building it through
  its constructor.
- Integration: `crates/ui/tests/it/growing_types.rs` (or the crate's own
  `tests/`) gains a case for a moved enum a game matches, with its `_`
  arm.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
