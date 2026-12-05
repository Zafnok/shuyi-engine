---
id: "2877"
title: "The skill pack, the preludes, the module list, the MCP tools and the glossary teach what 1.0 ships, and a public API change asks for a `Skills:` line"
type: infra
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 2877 — The skill pack, the preludes, the module list, the MCP tools and the glossary teach what 1.0 ships

## Context

Found by the retro of PRs #720–#830 (2026-12-04). Several PRs added
public items that the first release (2005) ships. The book and the
contract followed them, but other homes in the docs map
(`docs/README.md`, *People making games*) were left behind, mostly by a
handoff to a ticket that comes after the release. Each claim was checked
on `main` at 0839c3e5:

- **The stage-field skill says fixed point isn't built.** #800 (2139)
  shipped `Fx`, `FxVec2`, `FxRect` and `Angle` in `shuyi-core`
  ([ADR-0191](../../docs/adr/0191-the-numeric-core-fixed-point-vectors-rects-and-angles.md)),
  in the core's prelude. `skills/shuyi-stage-field/SKILL.md:59-61`
  still lists "Fixed-point numbers for those steps' positions and
  speeds" under *What is coming*. Its step 3 (lines 79–80) tells a game
  to count "in parts of a pixel (256 to the pixel) in an `i32`". 2139
  left the skill to 1119 (tier 2, after the release), and its completion
  notes have no `Skills:` line. #823 (2170) then edited step 4 of the
  same file for `Arena` and left lines 59–61 as they were.
- **New items are taught by paths no prelude holds.** ADR-0161 says a
  game names an engine item through a prelude, or a deeper path
  `tools/imports.ron` allows with why; `cargo xtask check-imports`
  holds the code of the templates, examples, book snippets and skill
  examples to it. These items are in no prelude
  (`crates/core/src/lib.rs:143-158`, `crates/platform/src/lib.rs`'s
  `prelude`):
  - `Arena` and `Id` (#823);
  - `AnimationClip`, `frame_at` and `AnimationSet` (#830);
  - `SortKey` (#822);
  - `Json` and `Csv` (#733, #744).

  The book names `Arena<T>` as `shuyi_core::Arena`
  (`site/content/learn/book/rules-as-commands.md:283`), and so does
  `skills/shuyi-stage-field/SKILL.md:85`. That path fails
  check-imports in code. Nothing failed only because no snippet uses it:
  the check reads `.rs` files only (`crates/xtask/src/imports.rs:24`,
  `ROOTS`). #800 put `Fx` in the prelude precisely because check-imports
  refused the book's snippet (2139's completion notes). The book's and
  the skills' prose hold about 120 code spans of the form
  `shuyi…::…` today (`rg -o '`shuyi(_[a-z]+)?::[A-Za-z_:]+'
  site/content/learn/book skills -g '*.md'`).
- **`shuyi modules` says the clips are parked.** `docs/modules.ron:68`
  has one answer, `movers` ("movers and drawn clips", by `default`,
  `parked`, tickets 1122 and 2231). 2231 (#830) shipped the clips, in
  1.0 by Nick's decision of 2026-12-01 (`docs/decisions.md`, *what 1.0
  is for*). 1122's movers are tier 2. The answer bundles the two, so an
  agent asking `shuyi modules` at 1.0 is told clips are parked.
  `docs/modules.md:58` says the same.
- **The MCP `playtest` tool's description speaks of turn games only.**
  `crates/cli/src/mcp.rs:1181-1187` says "commands" and "turns". #759
  (2164) made `playtest` judge tick games with pilots, and
  `docs/contract.md:523` says so.
- **The glossary lacks three words the book now teaches**:
  - *story variable* (`games-and-screens.md:332-333`, #763);
  - *arena* (`rules-as-commands.md:280-290`, #823);
  - *fixed point* (`rules-as-commands.md:257-278`, with a `newcomer`
    box on the topic, #800).

  The terms check (`crates/xtask/src/book/terms.rs:5-9`) only reads
  bolded words, and none of the three is bold.
- **No gate asks for the skill pack when the public API changes.**
  `cargo xtask docs-rules` (`tools/docs-rules.ron`) asks for a skill
  only on a change to a schema, the template, a format or a problem
  code: paths. CI's `api` job already asks for the book on a listing
  change (`book_rule`, `crates/xtask/src/api.rs:1281`, ticket 2815),
  with a `Book:` line as the waiver. There is no `Skills:` twin, so
  2139 merged with neither a skill change nor a `Skills:` line.

## Nick input

None.

## Scope

**In:**
- **The stage-field skill** (`skills/shuyi-stage-field/SKILL.md`): *What
  exists* names `Fx`, `FxVec2`, `FxRect` and `Angle` (positions,
  speeds, areas and directions; `from_px`, `floor_px`), and *What is
  coming* drops fixed point. Step 3 counts in `Fx` and `FxVec2` in
  place of a hand-rolled `i32` at 256 to the pixel. Step 4 (the arena)
  names the path a game writes. **Either order with 1119:** if 1119 is
  done, it taught `Fx` and `Arena` there: check the text against this
  list and fix only what is left; if not, write it here, and 1119 then
  teaches only its example sim's inertia.
- **The preludes** (ADR-0161): each item above is in a prelude, or under
  an `allowed` entry of `tools/imports.ron` with why:
  - `Arena` and `Id` in `shuyi_core::prelude` (a rules crate names
    them);
  - `SortKey` beside `GlyphBuffer` in `shuyi::prelude`;
  - `AnimationClip`, `frame_at` and `AnimationSet` where a screen that
    draws a clip gets them (`shuyi::prelude`, or `shuyi::assets::anim`
    allowed as `shuyi::assets::ron` is);
  - `Json` and `Csv` allowed as `shuyi::assets::ron` is, behind their
    features.

  Adding a name to a prelude is additive, but a glob of two preludes
  that both export one name is ambiguous where it's used. `Id` is a
  common word, so check that no other prelude exports one, and say so
  in the PR.
- **Prose paths are held to the same rule**
  (`crates/xtask/src/imports.rs`): `cargo xtask check-imports` also
  reads the Markdown pages of `site/content/learn/book/` and `skills/`.
  Each inline code span or fenced `rust` block that names a path into an
  engine crate passes when:
  - the code check would pass it; or
  - it is a crate's root and one name (`shuyi_core::Arena`), and that
    name is one the same crate's prelude re-exports, read from the
    prelude's `pub use` lines with the lexer the check already uses.
    A deeper path (`shuyi_core::missing::Arena`) gets no such pass: the
    code check alone judges it.

  So `shuyi_core::Arena` passes once `Arena` is in the core's prelude.
  The failure names the page and line. The ~120 spans today are fixed,
  or allowed in `tools/imports.ron` with why.
- **The module list** (`docs/modules.ron`, `docs/modules.md`): the
  `movers` answer keeps its id (the wizard's and `new`'s default, which
  `crates/cli/src/contract/new/wizard/tests.rs` reads), is named
  "movers", and lists 1122 only. The shipped clips are no longer under a
  parked answer: 2231 joins `flat`'s tickets under *How is the world
  drawn?* (ready, the default engine). `docs/modules.md:58` says "The
  default engine's movers, or one of these". `cargo xtask check-modules`
  passes. **Either order with 1122:** if 1122 is done, `movers` is ready
  already: nothing to do but the name and `flat`'s tickets; if not,
  1122 sets `movers` ready when its kit lands, and its clause no longer
  speaks of the clips.
- **The MCP `playtest` description** (`crates/cli/src/mcp.rs`): a game
  that steps in time plays pilots, one a seat, its tries counted in
  steps. One sentence, kept under the tool list's size budget (3471's
  check). `docs/contract.md`'s *The MCP server* needs no change.
- **The glossary** (`site/content/learn/book/glossary.md`):
  - *Story variable*, under *Making games*, linking
    `games-and-screens.md`;
  - *Arena*, under *Shuyi*, linking `rules-as-commands.md`'s *Many
    things at once*;
  - *Fixed point*, under *Programming*, linking `rules-as-commands.md`'s
    *Positions and angles*.

  Each word is bolded where the page defines it, so the terms check
  holds it from now on.
- **A `Skills:` line for an API change**: `skills_rule` in
  `crates/xtask/src/api.rs`, beside `book_rule`, with the same shape. A
  PR whose public API changed (`verdict` is not `Label::None`) changes a
  file under `skills/`, or names no ticket's work, or its done ticket's
  `## Completion notes` hold a `Skills:` line (the `waived` helper
  `book_rule` uses). `run` calls it where it calls `book_rule`. The docs
  map's skill-pack row (`docs/README.md`) adds "a public item a game
  names" to its *update it on a change that …* and names the job's rule,
  as the book's row does.

**Out (do not do):**
- The book's project matching `shuyi new` (step 1's `stages::first`, no
  `created_with`): 2850, After MVP. Whether the first release waits for
  it is Nick's question, not this ticket's.
- The stage-field skill's worked example and leaving its `waits_for`:
  1119, 1120 and 1122 (1122's **From 1134** clause).
- The `shuyi-net` skill and online play's docs: 2854 and 2855.
- The shuyi-animate skill's worked example: 3759.
- One rect type and one clock for clips (2173, done): this ticket names
  `AnimationClip`, `frame_at`, `ImageRect`, `Rect::from` and
  `Ctx::clock_ms` as ADR-0198 left them.

**Estimated size:** about 1,400 lines (code 450, tests 350, docs and
prose fixes 600).

**Split:** past 900 lines, split off the prose path check (the fourth
**In** item and its fixes of the ~120 spans) into a new ticket of this
milestone and tier, added to 2005's `blocked_by`.

## Implementation steps

1. Read `docs/README.md` (*People making games*), ADR-0161,
   `crates/xtask/src/imports.rs`, `tools/imports.ron`,
   `crates/xtask/src/api.rs` (`book_rule`, `ways`, `waived`, and its
   call in `run`) and `crates/xtask/src/book/terms.rs`.
2. Add the preludes' names, or `allowed` entries, and run
   `cargo xtask check-imports`.
3. Fix the stage-field skill and run `shuyi check-skills`.
4. Write the prose half of check-imports with its tests, then fix or
   allow what it finds in the book and the skills (the **Split** line
   says where to stop).
5. Edit `docs/modules.ron` and `docs/modules.md`; run
   `cargo xtask check-modules` and `shuyi modules`.
6. Edit the `playtest` description; run the MCP tests
   (`crates/cli/src/mcp/tests.rs`) and the tool list's size check.
7. Add the glossary rows and the bold words; run the terms check and
   `cargo xtask check-links`.
8. Write `skills_rule` and its tests, call it, and update the docs map's
   row.

## Acceptance criteria

- [ ] `rg -n 'What is coming' -A4 skills/shuyi-stage-field/SKILL.md`
      no longer names fixed point, and steps 3 and 4 name `Fx`,
      `FxVec2` and `Arena` by a path check-imports passes.
- [ ] A Rust file under `skills/` naming `Arena`, `Id`, `SortKey`,
      `AnimationClip`, `frame_at`, `AnimationSet`, `Json` or `Csv` by a
      prelude's path, or an allowed one, passes `cargo xtask
      check-imports` (a unit test per item, or one table test).
- [ ] check-imports fails a book page whose prose names
      `shuyi_ui::frame::glyph_buffer::SortKey` (deep, not allowed),
      naming its page and line, passes `shuyi_core::Arena` once
      `Arena` is in the core's prelude, and fails
      `shuyi_core::missing::Arena` (unit tests on Markdown text).
- [ ] `cargo xtask check-imports` passes on the book and the skills.
- [ ] `shuyi modules` lists no ticket of a done clip under a parked
      answer, and `movers` lists 1122 only.
- [ ] The `playtest` tool's description names pilots and steps.
- [ ] The glossary has *Story variable*, *Arena* and *Fixed point*,
      each word bold where its page defines it, and the terms check
      passes.
- [ ] `skills_rule` fails a ticket PR whose listing changed, with no
      file under `skills/` and no `Skills:` line. It passes one with
      either, and a PR whose API didn't change (unit tests, as
      `book_rule`'s).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: check-imports on Markdown (a span, a fenced block, a path in a
  prelude, a deep path, a root path of an item the prelude re-exports);
  the new preludes' names; `skills_rule`'s four cases.
- Property: none.
- Snapshot / integration: the MCP tool list's snapshot or size test, if
  the description is in one; `shuyi check-skills`;
  `cargo xtask check-modules`.

## Progress

- Steps 2 and 4: preludes hold `Arena`, `Id`, `SortKey` and the clips; `Json`/`Csv` allowed; check-imports reads the book's and the skills' pages, and the 99 spans it found are fixed or allowed. check-imports ok. Next: step 3, the stage-field skill.
- Steps 3, 5, 6 and 7: the stage-field skill teaches `Fx`, `FxVec2`, `FxRect`, `Angle` and `Arena` (check-skills ok); `movers` lists 1122 only and 2231 is `flat`'s (check-modules ok); `playtest`'s description names pilots and steps (MCP tests ok); the glossary has the three words, bold where defined (check-book, check-links ok). Next: step 8, `skills_rule`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
