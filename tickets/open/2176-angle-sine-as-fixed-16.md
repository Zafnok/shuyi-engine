---
id: "2176"
title: "An angle's sine and cosine are `Fixed<16>`: `Angle::sin` and `cos` return the fraction type, and `Angle::UNIT` goes"
type: infra
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2172"]
nick_input: none
completed:
---

# 2176 — An angle's sine and cosine are `Fixed<16>`

## Context

ADR-0198 (2173) names one type for a fraction in `0..=1` or `-1..=1`:
`shuyi_core::Fixed<16>`. 2173 moved noise samples to it. `Angle::sin`
and `Angle::cos` (`crates/core/src/angle.rs:75`, `:91`) still return an
`i32` in 1/65,536, with `Angle::UNIT = 65_536` (`:59`) as its 1: the same
number as a `Fixed<16>`, without the type. ADR-0198 §4 left them to
this ticket, because 2172 was rewriting their callers: `sin_fx`,
`cos_fx` and `FxVec2::from_angle`'s `along` (`crates/core/src/fx/vec2.rs`).

**From 2172 (done):** those callers round toward zero now (ADR-0199);
read them as 2172 left them.

The other `.sin()` and `.cos()` calls in the workspace are `f32`'s or
`f64`'s (the cursor, the ranges, the sound parity tools), not `Angle`'s.

## Nick input

None. Nick decided that the types are consolidated before 1.0
(`docs/decisions.md`, *what 1.0 is for*); the type is technical
(ADR-0198).

## Scope

**In:**
- `Angle::sin` and `Angle::cos` return `Fixed<16>`; `Angle::UNIT` goes
  (a game writes `Fixed::<16>::ONE`); `Angle::rotate` reads the raw
  values, as today.
- `sin_fx` and `cos_fx` read the `Fixed<16>`'s raw value, rounded as
  2172 left them; `along` the same.
- The table's values don't change: `angle`'s tests compare the raw
  values with the same exact sine.
- A `Breaking:` line and a `migration` block for `Angle::sin`, `cos`
  and `UNIT`; ADR-0191's `Status:` line needs nothing (ADR-0198 amends
  it).

**Out (do not do):**
- The `Fx` functions' rounding (2172).
- Rotated sprites (2335).

**Estimated size:** about 150 lines (code 50, tests 60, docs and
migration 40).

## Implementation steps

1. Read ADR-0198 §4, `crates/core/src/angle.rs` and its tests, and
   `crates/core/src/fx/vec2.rs` as 2172 left it.
2. Change the return types and `UNIT`; follow the compiler.
3. Write the migration, search the game for `Angle::UNIT`, `.sin()` and
   `.cos()` on an `Angle`, and run the gates.

## Acceptance criteria

- [ ] `Angle::sin` and `Angle::cos` return `Fixed<16>`, and
      `rg -n 'pub const UNIT' crates/core/src/angle.rs` finds nothing.
- [ ] The sine table's raw values are unchanged (its tests pass as they
      are, reading `.raw()`).
- [ ] Each moved item has a `Breaking:` line and a `migration` block.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Angle::QUARTER.sin() == Fixed::<16>::ONE`, `Angle::HALF.cos()
  == -Fixed::<16>::ONE`; the table against the exact sine.
- Property: `sin_fx` is `sin().raw()` divided by 256 and rounded as
  2172 rounds it (toward zero), and `cos_fx` the same: not
  `sin().convert::<8>()`, which floors (step 129: `sin()` is -1,608,
  which `convert` makes -7 and 2172's rule -6).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
