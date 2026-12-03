---
id: "3556"
title: "Before the first release, every growable type is under ADR-0039: the exhaustive list's `open` types are moved or argued, and the constructor check reads `Result<Self>`, `Option<Self>` and private-field types"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3556 — Before the first release, every growable type is under ADR-0039: the exhaustive list's `open` types are moved or argued, and the constructor check reads `Result<Self>`, `Option<Self>` and private-field types

## Context

The retro of PRs #489–#680 (2026-11-28, *public API*, problems 1 and 2)
found two holes in how
[ADR-0039](../../docs/adr/0039-public-types-that-can-grow-non-exhaustive-config-and-views-with-constructors-plain-values-left-open.md)
and [ADR-0151](../../docs/adr/0151-constructors-take-no-two-neighbouring-numbers.md)
are held, both on the way to the first release (2005).

**The `open` types.** 2096 (#672) made `cargo xtask api` hold every
exhaustive public struct and enum to `tools/exhaustive.ron`, under a
kind: `plain`, `closed`, `private` or `open`. `open` means "may grow and
hasn't moved yet"; the list only shrinks, and each type moves "in the
PR that grows it". ADR-0039's *When* says that before a crate's first
release only the types *an open ticket plans to grow* move at once
(2082 to 2086, Nick's decision of 2026-11-14, *no run of breaking
versions after the MVP*, quoted in 2005's Context). Every other `open`
type ships in 0.1 exhaustive, and its first new field or variant is a
major version of its crate: the run of breaking versions that decision
rules out.

Counted on 2026-11-28 at `b5f697ce` (a script over the file's `open:`
lists): **350 `open` paths, 258 distinct type names** (264 counting a
name once per crate):

| Crate | Paths | Names |
| ----- | ----- | ----- |
| `shuyi-cli` | 115 | 106 |
| `shuyi-ui` | 130 | 79 |
| `shuyi-assets` | 62 | 56 |
| `shuyi-core` | 36 | 16 |
| `shuyi-embed` | 2 | 2 |
| `shuyi-net` | 2 | 2 |
| `shuyi-platform`, `shuyi-playdate`, `shuyi-script` | 1 each | 1 each |

- **The contract's answers**: 42 of `shuyi-cli`'s names are under
  `shuyi_cli::contract::` (`DocsOutput`, `SfxOutput`, `DoctorOutput`,
  `EventsOutput`, `LintOutput`, `ModulesOutput`, …), each the typed
  answer of one operation, which grows with its operation.
- **Errors, outputs, events and problems**: 24 names, among them
  `shuyi_assets::{PackError, Problem}`,
  `shuyi_cli::{LoadError, ExportError, AppProblem, TargetProblem,
  Problem}`, `shuyi_ui::{BindError, FitProblem, ProfileError,
  StorageError}` and `shuyi_playdate::SdkEvent`. An error enum grows a
  variant whenever a new way to fail is found.
- **Added in the retro's window**, after ADR-0039 and before 2096's
  check existed, so grandfathered as `open` (dated by `git blame` of
  each definition): about 20 names, among them `ScaleMode` (2333, #541),
  `SfxOutput` (2277, #582), `DocsOutput`, `HowRow`, `Row`, `Found`,
  `Chunk`, `Page` and `Section` (3412), `LayerDef`, `CornersAt` and
  `SidesAt` (2243), `Roster` and `DotsSim` (2614), `Walk` and `Written`
  (2215, #527), `Question`, `Named` and `Target` (the wizard, 2502 and
  3424) and `Identity` (3049).

**The constructor check.** 3503's check
(`crates/xtask/src/api/constructors.rs`) fails a constructor that takes
two neighbouring numbers a caller could swap. It judges a `pub fn` only
when it is in a `#[non_exhaustive]` type's block (`constructors`,
`in_growing`, lines 54–80) and returns `Self` or its own type's path
(`function`, `returns_self`, lines 148–154). So these escape:

- returning `Result<Self, _>` or `Option<Self>`:
  `PcmFormat::new(rate: u32, channels: u32, limits)`
  (`crates/sound/src/pcm.rs:97`), `Capture::new(every: u32, count:
  u32)` (`crates/cli/src/frame_png.rs:91`), `LoopRegion::new(start_ms:
  u32, end_ms: u32)` (`crates/assets/src/audio.rs:497`), and a grep of
  `crates/` for such a signature finds more (each is judged only if its
  type is `#[non_exhaustive]` or `private`): `mix::Region::new(start:
  u64, end: u64)` (`crates/sound/src/mix.rs:95`),
  `ImageInfo::checked(width, height)` (`crates/assets/src/image.rs:74`),
  `bitmap::convert::Rgba::new(width, height, pixels)`
  (`crates/assets/src/bitmap/convert.rs:39`) and
  `frame::onebit::Image::new(width, height, data, mask)`
  (`crates/ui/src/frame/onebit.rs:269`);
- a kind-8 type (private fields, listed `private`), which is not
  `#[non_exhaustive]`: `Samples::new(rate: u32, channels: u32,
  samples)` (`crates/ui/src/audio/samples.rs:54`, `shuyi_ui::audio::Samples`
  is `private`), `Grid::from_cells(width: u16, height: u16, cells)`
  (`crates/core/src/grid.rs:100`).

**The game** (pin `230080db`, `gh search code --repo
ibasho-corp/visions-of-shuyi`, 2026-11-28): it names many `open` types, so
each move is a break it sees. `LayerDef` in
`crates/content/src/tileset.rs` (a field type, `Vec<LayerDef>`),
`PlaytestReport` and a `Found::Rate { … }` pattern in
`crates/tools/src/playtest.rs`, `NineSlice::new` in
`crates/content/src/frames.rs`, `ScaleMode` in its
`docs/engine/pins.md` and `tickets/open/1320-…`, `shuyi_cli::contract` in
`crates/tools/src/skirmish.rs` and `crates/tools/src/game_tools/tests.rs`.
A move breaks a game only where it builds the type by literal, matches
an enum without `_`, or destructures a struct without `..`; each such
place is a `find` of the move's `migration` block.

## Nick input

None. Nick decided on 2026-11-14 that a release brings no run of
breaking versions; how the types meet it is technical.

## Scope

**In:**

- **The constructor check reads more.** In
  `crates/xtask/src/api/constructors.rs`:
  - `function` reads a return of `Result<Self, _>`, `Option<Self>` and
    the same with the type's own path, as well as `Self`;
  - `constructors` judges the functions of a `#[non_exhaustive]` type and
    of a type `tools/exhaustive.ron` lists as `private` (kind 8), read
    with `exhaustive.rs`'s own parser, not a second one;
  - the module's doc and `tools/constructors.ron`'s header say so.
  - Optional: two neighbouring `bool`s are swappable too (`swappable`,
    kind `bools`). Take it if it finds fewer than about ten, each fixed
    or allowed; otherwise leave it and say so in the completion notes.
- **Each constructor it then finds** is fixed (a named constructor, a
  `with_<field>`, or a type that names the argument, such as
  `Channels` for `PcmFormat`'s channels) or allowed in
  `tools/constructors.ron` with why (a width then a height; a start then
  an end may be one, if the type's doc says so).
- **Every `open` type moved or argued.** Each of the 258 names, at each
  of its paths, either:
  - moves under ADR-0039: `#[non_exhaustive]` and a constructor that
    takes no two neighbouring numbers (ADR-0151), or private fields with
    `#[must_use]` setters (kind 8), and its paths leave
    `tools/exhaustive.ron`; or
  - is argued: it moves to `plain`, `closed` or `private`, with a `//`
    comment above its line saying why it can't grow (its fields are its
    whole meaning; the set is closed; no game builds it).
  Errors, outputs and events, and the contract's answers, go first:
  they are the ones that grow. At the end every crate's `open: [...]` is
  empty, and `crates/xtask/src/api/exhaustive.rs` refuses an `open` key
  at all (the kind is gone from the file's header, its parser and
  ADR-0039).
- **ADR-0039 amended** (`write-adr`, an amendment, not a new ADR): its
  *When* says every exhaustive type, not only those an open ticket
  plans to grow, is under the ADR or argued before a crate's first
  release; its *How it is held* drops the `open` kind and names the
  wider constructor check.
- **Public types** (ADR-0039): this ticket adds no new type; it moves
  existing ones. Each constructor it adds follows ADR-0151.
- **What the game sees.** Each moved type is a break: a `Breaking:`
  line in the completion notes (one per type, or one per crate's types
  where a single sentence covers them, as `tickets/README.md`'s form
  allows) and a `migration` block whose `find` lists the literal or the
  match a game writes. The game's PR that moves the pin follows; the
  game's uses found above are the first `find`s to check.
- **3442 is done** (#687, ADR-0170). Every name this adds (a
  constructor, a `with_` setter) is US-spelled, and its `api-text
  --check` holds it. The types 3442 renamed (`CenterFill`, `ColorGroupDef`,
  `Scroll::Centered`, `Rule::SharedColor`) are moved or argued under
  their new names.
- **The first release ships no deprecated item.** 3442 kept each old
  UK name one release as a `#[deprecated]` alias (ADR-0170): `CentreFill`,
  `ColourGroupDef`, `with_centre`, `print_centred`, `centre_x`,
  `centred_on` and the rest (`git grep -n '#\[deprecated' crates`).
  Nothing is released yet, so an alias protects no game but ours, which
  pins by git. This ticket deletes every alias 3442 added, and
  the preludes' old names (`shuyi::prelude::print_centred`). It
  amends ADR-0170: before the first release a rename has no alias,
  only a `Breaking:` line and a `migration` block; after it, ADR-0170's
  one release of alias holds. The files' keys that read the UK
  spelling too (`colour:`, `colours:`) stay, since a file isn't
  compiled. The game moves off the old names at its pin bump: its uses
  of `print_centred`, `centre_x` and `centred_on` are the `find`s
  (`gh search code --repo ibasho-corp/visions-of-shuyi print_centred`).

**Out (do not do):**

- The engine's own `_` arms on the enums this moves naming every
  variant: 2097 (After MVP) checks that on nightly. Add the `_` arms
  the build needs, nothing more.
- Splitting `shuyi-cli` into a contract crate: 3517. The moved types
  keep their paths here.
- Traits (ADR-0039 kind 7) and struct-like enum variants (the last
  sentence of kind 6), as 2096 left them.
- Pruning duplicate re-export paths of one type: each path is moved or
  argued as it is.

**Estimated size:** about 7,000 lines (code 3,200, tests 2,000, data
1,100, docs 700), counted from the steps and doubled: about 130 types
moved at about 20 lines each (the attribute, a constructor, its doc, the
literals in other crates and tests that become calls), the rest argued
at a line or two, `tools/exhaustive.ron` rewritten (486 lines), the
check about 300 with its tests, the ADR and the migration blocks.

**Split:** past 1,500 lines, finish the step in progress and open the
PR; split the crates not yet done into new tickets, one per crate
(`shuyi-ui`, `shuyi-assets`, `shuyi-cli`'s non-contract types, then
`shuyi-core` and the small crates together), each `blocked_by:
["3556"]` and milestone MVP, and add each to 2005's `blocked_by`. The
last of them removes the `open` kind (step 7). Steps 1–3 always stay in
this ticket.

## Implementation steps

1. **The check.** Widen `function`'s `returns_self` to `Result<Self, _>`
   and `Option<Self>` (and the own-path forms), and `constructors` to
   the `private` types of `tools/exhaustive.ron` (pass the parsed file
   in from `api.rs`, where `exhaustive::check` already reads it). Unit
   tests in `crates/xtask/src/api/tests.rs` beside 3503's.
2. **Its findings.** Run `cargo xtask api`; fix or allow each
   constructor it now fails, starting with the seven named in the
   Context (`PcmFormat::new`, `Capture::new`, `LoopRegion::new`,
   `Samples::new`, `Grid::from_cells`, and whichever of the grep's others
   the check reaches).
3. **ADR-0039's amendment**, and the header of `tools/exhaustive.ron`.
4. **Errors, outputs, events and problems** (the 24 names), then the
   contract's 42 answers: each `#[non_exhaustive]`. An error or answer
   built only inside its own crate needs no constructor; one a game or
   another engine crate builds gets one. Fix each literal and exhaustive
   match in other crates, `templates/`, `examples/`, `site/snippets`
   and `skills/`.
5. **The rest, crate by crate**: `shuyi-core`, `shuyi-assets`,
   `shuyi-ui`, `shuyi-cli`, then the small crates. For each name, grep
   `tickets/open` (`grep -rnw '<Name>' tickets/open`); a ticket that adds
   a field to it now adds it to a `#[non_exhaustive]` type, which needs
   no change to that ticket. Argue a type only with a reason a reader
   can check.
6. **The completion notes**: a `Breaking:` line and `migration` block
   per break, with `find` from the game's uses (search the game again
   at the pin the PR sees).
7. **The `open` kind removed** from `exhaustive.rs`, its tests and the
   file, once every list is empty. Only the head's file refuses an
   `open` key: `check` still reads the base's with a reader that takes
   its `open` lists, since the base (`main`) has them until this PR
   merges.
8. **Docs** (the `document` skill): the book's chapter on public types
   and `skills/`' text on building engine types, where they say a type
   is built by literal.

## Acceptance criteria

- [ ] `git grep -n '#\[deprecated' crates` finds no alias 3442 added, and
      ADR-0170 says a rename before the first release keeps no alias.
- [ ] `cargo xtask api` fails a constructor of a `#[non_exhaustive]` or
      a `private`-listed type that returns `Result<Self, _>` or
      `Option<Self>` and takes two neighbouring integers, floats or
      tuples of one type (a unit test for each return and each kind).
- [ ] `PcmFormat::new`, `Capture::new`, `LoopRegion::new`,
      `Samples::new` and the other findings are each fixed or in
      `tools/constructors.ron` with why.
- [ ] If the Split was not used: `tools/exhaustive.ron` has no `open`
      list, and `exhaustive.rs` fails a file that has one (a unit test).
      If it was: the crates this PR did have no `open` list, the PR names
      the split tickets, and the last of them carries this criterion
      (and step 7) word for word.
- [ ] Each type that left `open` for `plain`, `closed` or `private` has
      a comment saying why.
- [ ] ADR-0039 says every exhaustive type is under it or argued before
      a crate's first release.
- [ ] Completion notes: a `Breaking:` line with a `migration` block for
      each moved type a game can build or match.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the constructor check on fixture listings: `Result<Self, E>`,
  `Option<Self>`, the own-path forms, a `private` type's function, and
  a `Result<Self, _>` without a pair (not reported).
- Unit: if the Split was not used, `exhaustive.rs` refuses an `open` key
  in the head's file and still reads a base's file that has one; if it
  was, the last split ticket carries this test.
- Unit: one test per moved type that a game builds, building it through
  its constructor (so the mutants of each constructor die).
- Integration: the existing `crates/ui/tests/it/growing_types.rs` gains
  a case for a moved enum a game matches.

## Progress

- Coordination (2026-12-03): asked the 32 running local sessions. No
  session grows an `open` type. Each of these shares a file or a literal:
  - #800 (2139): adds `plain` lines (`Fixed`, `FxVec2`, `FxRect`,
    `Angle`, at each path) to `tools/exhaustive.ron`. The second to land
    keeps both.
  - #797 (2522): adds `shuyi_cli::contract::attach::serve::Bridge` to
    shuyi-cli's `private` list. The second to land keeps it.
  - #796 (2616): a new `shuyi-server` section, `private: [Handle,
    Server]`. It builds `NetEvent`'s variants, `DisconnectReason`,
    `PeerId(n)` and `ContentHash(n)` by literal, and names `DotsSim`.
  - #804 (3518): `tools/outside-module/` builds `GameHooks { .. }` and
    `ScreenHook { .. }`, and matches `shuyi::ui::text::Label`
    exhaustively. If those move, run its command
    (`tools/outside-module/README.md`).
  - #811 (3286, ticket only): plans `TileView::light`, and says TileView
    stays exhaustive. It waits to hear what this ticket does with
    TileView (session "Dark floors sight and unseen enemies").
  - Game literals (the `find`s of the migration): `Band { min, max }` and
    `Tried { .. }` (`shuyi_core::bots::playtest`), `Factor { num, den }`
    (`shuyi_ui` console), `ImageRect { x, y, w, h }`, `Picture { image,
    rect }`, `Borders { .. }` (nine_slice), `MenuItemView { .. }`.
  - Planned, on no branch yet: 2171's `Liveness` and 3738's result enum,
    both `closed` like `Solve`.
- Coordination went to game-repo chats and merged sessions too: Nick
  said that is wrong by default; 3754 (written here) is the guard.
- Step 1 done: the check reads `Result<Self, _>`, `Option<Self>`, the
  own-path forms and `private` types, and two neighbouring `bool`s (the
  optional part: none in the listings). Step 2 done: 20 findings, four
  fixed (`PcmFormat::new` takes `Channels`; `Capture::new(count)` with
  `every`; `HurryClock::new()` with `with_delay` and `with_factor`;
  `Noise::new(kind, period)` with `with_octaves` and
  `with_gain_percent`), the rest allowed with why. 3442's and 2226's
  aliases deleted. ADR-0195 amends 0039 and 0170 (a new ADR, per
  `write-adr`). `main` is red on `giving_up_covers_all_the_chain_added`
  (duplicate `desktop.md` edits from #808 and #809), not this branch's.
  Next: `tools/exhaustive.ron`'s header, then step 4; at 1,202 counted
  lines the PR ends after step 4 and splits the crates.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
