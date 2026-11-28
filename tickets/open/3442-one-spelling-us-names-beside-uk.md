---
id: "3442"
title: "One spelling of identifiers: the UK names renamed to US before the first release, and a spelling check in api-text over names, fields and RON keys"
type: feature
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3438"]
nick_input: none
completed:
---

# 3442 — One spelling of identifiers: the UK names renamed to US before the first release, and a spelling check in api-text over names, fields and RON keys

## Context

Split off 3438 at its size valve: its steps 3–5 (the ADR for one
spelling, the renames and the spelling check) and the part of its step 6
that follows them. 3438 gave the domain preludes and `cargo xtask
check-imports` (ADR-0161); 3413 gave `cargo xtask api-text`
(`crates/xtask/src/api_text.rs`) and its `--check`. The blind-spot audit
of 2026-11-23 (*Agent experience*, candidate 68) found that an agent
writes US spellings from memory, and each UK name it misses costs a Rust
compile round.

**Amended by the retro of PRs #489–#680** (2026-11-28, *batch 625–640*,
problem 1, and *public API*, problem 5):

- This ticket first planned to keep each old name one release as a
  `#[deprecated]` alias, as 2226 did for `Lang::english`. Nothing is
  released yet, so an alias would ship in 0.1 only to be removed in a
  later major version. Before 0.1 the names are **renamed outright**,
  each a break with a `Breaking:` line and a `migration` block.
- More UK names landed after 3438 chose US spelling, which this ticket
  didn't list: the nine-slice's (3249, #635) and the part sets' (2260,
  #639, and 2284, #655), and with them a RON key in a format a game writes.

**What is true today** (checked 2026-11-28 at `b5f697ce`):

- The public names mix spellings. `Color`, `EngineColor`, `ColorSet`
  and `Colors` are US. These are UK:
  - functions: `print_centred` (`crates/ui/src/screens.rs:44`,
    `crates/ui/src/frame/draw.rs:403`), `print_centred_styled`
    (`screens.rs:53`), `centre_x` (`screens.rs:37`), `centre`
    (`crates/ui/src/cinematic.rs:191`, `crates/ui/src/debug/camera.rs:125`),
    `centred_on` (`crates/ui/src/grid/camera.rs:23`), and
    `NineSlice::with_centre` (`crates/assets/src/nine_slice.rs:130`);
  - types and variants: `CentreFill` (`nine_slice.rs:33`),
    `ColourGroupDef` (`crates/assets/src/parts.rs:147`),
    `NarrationAlign::Centred` (`crates/ui/src/dialogue/text_box/glyph.rs:26`),
    `Scroll::Centred` (`crates/ui/src/widgets/list.rs:20`) and
    `Rule::SharedColour` (`crates/assets/src/onebit.rs:515`);
  - public fields: `NineSlice::centre` (`nine_slice.rs:104`),
    `PartsDef::colours` (`parts.rs:136`), `KindDef::colours`
    (`parts.rs:184`), `Appearance::colours` (`parts.rs:427`) and
    `corners::Rim::colour` (`crates/assets/src/corners.rs:139`).
- Two of those fields are **RON keys** of a format: `colours:` in a
  part-set file (`PartsDef` and `KindDef` derive `Deserialize` with
  `deny_unknown_fields`; `crates/assets/tests/fixtures/parts/faces.ron:7`,
  `docs/formats.md`'s part sets, about line 731) and `colour:` in a
  `<name>.corners.ron` recipe's `rim`
  (`crates/assets/src/corners/recipe.rs:10`, the book's
  `site/content/learn/book/frame-and-skins.md:158`).
- A grep of `crates/`, `templates/`, `examples/`, `site/`, `skills/`
  and `docs/` (ADRs left out) counts the call sites: `print_centred`
  133 lines in 40 files, `centred_on` 22 in 18, `centre(` 27 in 6,
  `Centred` 17 in 6, `centre_x` 10 in 3, `CentreFill` 16 in 4,
  `with_centre` 7 in 3, `SharedColour` 5 in 2, `ColourGroupDef` 4 in 2,
  `colours:` 23 in 10, `colour:` 31 in 21 (some of them prose).
  No other public name holds `colour`, `centre`, `behaviour`, `licence`,
  `normalise`, `initialise` or `favour` (`crates/xtask`'s
  `changes::…::behaviour` is not published; `shuyi-app`'s `Recolour` is
  private).
- `shuyi_platform::prelude` exports `print_centred`; 3438's
  `shuyi::prelude::text` exports `print_centred_styled`.
- Its milestone is MVP, since a rename after the release is a major
  version. Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`,
  2026-11-28, *the first release's guards*), and 2005 waits for it.

**The game** (pin `230080db`, `gh search code --repo
Zafnok/visions-of-shuyi`, 2026-11-28): `print_centred` in at least 10
files (`crates/ui/src/screens/*/glyph.rs`, `debug/scene_preview.rs`, and
its `.claude/skills/shuyi-screen/example/about.rs`), `centre_x` in 8
(`screens/*/glyph.rs`, `screens/mod.rs`), `centred_on` in
`map_view/place.rs`, `screens/battle/mod.rs`, `playdate/src/card.rs` and
`.claude/skills/shuyi-stage-grid/SKILL.md`, `NarrationAlign` in
`screens/dialogue/glyph.rs`. game#1380 framed the battle's windows with
the nine-slice: its code calls `NineSlice::new` only
(`crates/content/src/frames.rs`), and `CentreFill` appears only in its
done ticket; `ColourGroupDef`, `with_centre` and a part-set file have no
hit. With no aliases, the game stops building at the pin that takes this
ticket: its PR that moves the pin renames its calls, from the
`migration` blocks' `find` lists.

## Nick input

None. The spelling of identifiers is a technical choice, recorded in an
ADR.

## Scope

**In:**

- **One spelling.** US spelling for identifiers and format keys,
  matching `Color` and Rust's own crates; prose keeps the house
  spelling. A new ADR records it (the `write-adr` skill), and that
  before 0.1 a rename is outright, with no deprecated alias.
- **The renames, outright:** `print_centered`, `print_centered_styled`,
  `center_x`, `center` (both), `centered_on`, `NineSlice::with_center`,
  `CenterFill`, `ColorGroupDef`, `NarrationAlign::Centered`,
  `Scroll::Centered`, `Rule::SharedColor`, and the fields
  `NineSlice::center`, `PartsDef::colors`, `KindDef::colors`,
  `Appearance::colors` and `Rim::color`. The old names are gone: no
  `#[deprecated]` alias and no `#[serde(alias)]`. Every call site in
  `crates/`, `templates/`, `examples/`, `site/` and `skills/` moves.
  `shuyi_platform::prelude` exports `print_centered` and
  `shuyi::prelude::text` `print_centered_styled`, in place of the old.
  `check_text.rs`'s list of text sinks names the new one
  (`crates/cli/src/check_text.rs:841`).
- **The format keys:** the part-set file's `colours:` becomes `colors:`
  and the corner recipe's `colour:` becomes `color:`. An old key is an
  unknown field (both types `deny_unknown_fields`), so a game's file
  with it fails to load with the field's name; the fixtures,
  `docs/formats.md`'s part sets and corner recipes, and the book's
  example move. Neither format has a version field, so no upgrade step.
- **The spelling check** in `cargo xtask api-text --check`, with
  `api_text::UK_SPELLINGS` (`centre`, `centred`, `colour`, `behaviour`,
  `normalise`, `initialise`, `favour`, `licence`), fails on:
  - a public item's name (function, type, variant, constant, module);
  - a public struct field's name;
  - a RON key of a registered format: a field of a type that derives
    `Deserialize` in an engine crate's source, public or not, and each
    `#[serde(rename = …)]` or `alias` string, so a private `…Def`
    struct is held too.
  Each failure names the item or the file and line, and the US form.
- **Public types** (ADR-0039): no new type. Renamed types and variants
  keep their marks: `CentreFill`, `ColourGroupDef` and `NarrationAlign`
  are `#[non_exhaustive]`; `Scroll` and `onebit::Rule` are `open` in
  `tools/exhaustive.ron` and change only their variant there (the paths
  stay). `CenterFill` and `ColorGroupDef` keep their paths' entries out
  of `tools/exhaustive.ron`, as today.
- **Either order with 3556:** if 3556 is done, it has moved or argued
  `Scroll` and `onebit::Rule` and may have added constructors or
  `with_` setters to the types renamed here; rename any of theirs that
  hold a UK spelling, and the check passes on its additions. If not,
  nothing more to do: 3556 moves the types after this under their US
  names, and its own additions are US-spelled.
- `grey` (`crates/assets/src/lighting.rs:70`, and the part sets' "keyed
  greys") is not renamed: the list leaves it out, as common in US
  English too.

**Out (do not do):**

- A `#[deprecated]` alias or a `#[serde(alias)]` for an old name: before
  0.1 a rename is outright.
- Renaming anything for taste beyond the UK spellings, or changing the
  house prose style. Private names (`draw_centred`, `Recolour`, test
  names) may move with their neighbours but are not checked.
- The nine-slice's data file, 2235 (After MVP), which plans a `centre`
  key and `CentreFill` in `NineSliceDef`, and 2338 (After MVP), which
  plans `CentreFill` and `with_centre`. Whichever lands after this
  ticket uses the US names; the spelling check fails it otherwise.
- The preludes and the import check: 3438 (done).

**Estimated size:** about 1,300 lines (code 250, tests 150, call sites
700, docs 200), counted from the steps and doubled: about 320 lines of
call sites, each a line removed and a line added, the check with its
fixtures, and the format docs. The aliases' tests of the first plan are
gone.

**Split:** past 1,200 lines, split off step 4's RON-key part of the
check (the source scan of `Deserialize` fields) into a new ticket,
keeping the format keys' renames here.

## Implementation steps

1. **The ADR** for one spelling of identifiers and format keys, with
   the rule that before 0.1 a rename is outright (`write-adr`).
2. **The renames**: the functions, types, variants and fields above,
   every call site in this repository (`templates/` still passes
   `cargo xtask check-imports`), the preludes, and `check_text.rs`'s
   list of text sinks.
3. **The format keys**: `colors:` and `color:`, the fixtures and the
   recipes' examples in `recipe.rs`'s doc and the book.
4. **The spelling check** in `api_text.rs`'s `--check`, with
   `UK_SPELLINGS`: names and public fields from the rustdoc index, and
   the RON keys from a scan of the engine crates' source.
5. **Docs** (the `document` skill): `docs/formats.md`'s part sets and
   corner recipes, the book's *Games and screens* and *The frame and
   skins*, and the shipped skills' text, with the new names.

## Acceptance criteria

- [ ] `print_centered`, `print_centered_styled`, `center_x`, `center`
      (both), `centered_on`, `NineSlice::with_center`, `CenterFill`,
      `ColorGroupDef`, `NarrationAlign::Centered`, `Scroll::Centered`,
      `Rule::SharedColor` and the fields `NineSlice::center`,
      `PartsDef::colors`, `KindDef::colors`, `Appearance::colors` and
      `Rim::color` exist, and no old name does.
- [ ] No code, fixture or doc in this repository (ADRs and done tickets
      left out) names an old one. `shuyi check` reads a text sink by
      its new name.
- [ ] A part-set file with `colors:` and a corner recipe with `color:`
      load; one with the old key fails with an unknown-field error
      naming it (a unit test each).
- [ ] `cargo xtask api-text --check` fails on a public item, a public
      field and a `Deserialize` field or `rename` named with a UK
      spelling, each with its own message naming the US form, and
      passes on this branch.
- [ ] The ADR for one spelling is in `docs/adr/` and its README.
- [ ] Completion notes: a `Breaking:` line per renamed item (one per
      crate where a sentence covers them), each with a `migration`
      block whose `find` lists the old names, and a `Breaking:` line
      for each format key, whose block's `before` and `after` are the
      file's line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the spelling check on a fixture index (a name, a field) and a
  fixture source file (a `Deserialize` field, a `rename`), each failing,
  and a US-spelled one passing.
- Unit: the old format keys refused, the new ones read.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
