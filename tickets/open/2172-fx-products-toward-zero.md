---
id: "2172"
title: "A speed slowed by friction stops in both directions: Fx gains products that round toward zero, directions mirror, and F stays at 30 or less"
type: feature
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 2172 — A speed slowed by friction stops in both directions

## Context

The retro of PRs #720–#830 (2026-12-04) read #800 (2139), which wrote
the numeric core (ADR-0191): `Fixed<F>`, `Fx = Fixed<8>`, `FxVec2`,
`FxRect` and `Angle`. Every product and quotient rounds toward negative
infinity (ADR-0191 §2), and so do the direction functions. That makes
`Fx` arithmetic lopsided by sign:

- `Fixed::saturating_mul` (`crates/core/src/fx.rs:187`, which `*` calls)
  is `(a * b) >> F`. A speed of −1 raw slowed by a friction of 15/16
  (raw 240) is `-240 >> 8`, which is −1, at every step: it **never
  reaches 0**. The same speed going right, +1 raw, becomes 0 at the
  first step. A thing moving left or up creeps forever at 1/256 of a
  pixel a step, and one moving right or down stops. The module's own
  doctest shows the floor:
  `Fx::from_raw(-1) * Fx::from_ratio(1, 2) == Fx::from_raw(-1)`
  (`fx.rs`, module docs). `/` floors the same way (`saturating_div`).
- `Angle::sin_fx` and `cos_fx` (`crates/core/src/angle.rs:111`, `:117`)
  are the table's value `>> 8`, and `FxVec2::from_angle`'s `along`
  (`crates/core/src/fx/vec2.rs:145`) is `(trig * len) >> 16`. The table
  is symmetric (`sin(-a) == -sin(a)`), but the shift isn't. So a shot
  fired at an angle and one fired at its mirror get speeds that differ by
  a raw unit, and drift apart over the steps. `FxVec2::normalize` floors
  each part with `div_euclid` (`vec2.rs:141`), with the same effect.
- ADR-0191 §2 (line 45) says the floor is "one rule, so a value stepped
  forward and its mirror stepped back agree to the bit". For products
  that is false: `(-v) * k` is not `-(v * k)`. Its *Alternatives
  considered* weighs only rounding to the nearest against the floor, and
  never truncation toward zero, which is the rounding that keeps the sign
  symmetric.

A replay still matches, so no determinism test can catch this. What
breaks is how the game feels, and the first users are 1119's inertia
("it slows down when let go") and 1122's top-down controller
("acceleration, top speed and friction"). Both are tier 2. The types ship
in the first release (Nick, 2026-12-01, `docs/decisions.md`, *what 1.0
is for*: "One number type is in 1.0"). This is the last time the
rounding can change without breaking a game, and the change is cheap.

The retro found two smaller holes in the same PR:

- `Fixed<F>` says "`F` from 0 to 30" (`fx.rs:49`, ADR-0191 §1), and
  nothing enforces it. With `F = 31`, `ONE` is `1 << 31`, which is
  `i32::MIN`, a negative one, and `sqrt` wraps (its comment's bound,
  "below 2^31 for F ≤ 30", fails).
- `FxVec2` derives `PartialOrd` and `Ord` (`vec2.rs:25`), which order
  vectors by x and then by y. That order means nothing for a vector.
  `FxRect` derives neither. No code or open ticket orders `FxVec2`s or
  uses one as a map's key (`rg "BTree\w*<FxVec2|sort.*FxVec2"` over
  `crates` and `tickets/open` finds nothing).

No game uses these types yet. `gh search code --repo
ibasho-corp/visions-of-shuyi` for `FxVec2`, `sin_fx`, `from_angle` and
`shuyi_core::Fx` found nothing on 2026-12-04. The game pins
`81ff016feb4c4c5dc6edb73a4df526f7b4c24128`.

## Nick input

None.

## Scope

**In:**
- **Products that round toward zero**, written once for every `F` in
  `crates/core/src/fx.rs`:
  - `Fixed::mul_toward_zero(self, rhs) -> Self`;
  - `Fixed::div_toward_zero(self, rhs) -> Self` (it panics on 0, as `/`
    does).

  Both are worked in `i64`, round toward zero (Rust's `/` on `i64`) and
  saturate as `*` and `/` do. `FxVec2::scale_toward_zero(self, k: Fx)`
  scales each part with `mul_toward_zero`. The docs of `*` and `/` say
  that they floor, and point to these for a speed slowed by a factor.
  `*`, `/`, `floor_px`, `convert` and `from_ratio` keep the floor: the
  floor is still the rule for "which pixel is it in".
- **Directions mirror.** `Angle::sin_fx`, `Angle::cos_fx`, `along`
  (`FxVec2::from_angle`) and `FxVec2::normalize` round toward zero, so
  that `from_angle(-a, len)` is `from_angle(a, len)` with y negated, and
  `(-v).normalize(len)` is `-(v.normalize(len))`. `normalize` keeps its
  bound: its result is within 2 raw units of `len`. `sin` and `cos` in
  1/65,536 don't change.
- **`F` at most 30, checked when compiled.** An associated constant that
  asserts `F <= 30` (`const VALID: () = assert!(F <= 30, …)`), evaluated
  in each constant (`ZERO`, `ONE`, `MIN`, `MAX`) and in `from_raw`,
  `from_int` and `from_ratio`. Then `Fixed::<31>` fails to compile as
  soon as it is made. A `compile_fail` doctest shows it.
- **`FxVec2` drops `PartialOrd` and `Ord`.** `Angle` keeps its own:
  steps in a turn have an order, and it is `u8`'s. If a step of this
  ticket finds a real use for ordering vectors, keep the derive and say
  why in its docs and in ADR-0191's amendment.
- **A new ADR that amends ADR-0191** (the `write-adr` skill, step 5):
  it amends §2 (which products floor and which round toward zero, and
  why, with the friction example) and §4 (the `Fx` sine and cosine round
  toward zero). Its *Alternatives considered* weighs making `*` itself
  round toward zero against keeping the floor beside a second product.
  ADR-0191's `Status:` line names the new ADR. Its §2 claim about the
  mirror is not edited in place: the new ADR corrects it.
- **The golden table** `crates/core/tests/golden/fx.ron`: rows for the
  new products, re-blessed for the `angle`, `vec` and `normalize` rows
  whose values move. CI checks them on x64, ARM64 and wasm32.
- **The book:** *Positions and angles* in
  `site/content/learn/book/rules-as-commands.md` (around line 272,
  "Products and quotients round down") says which product to use to slow
  a speed, and `site/snippets/src/rules.rs` shows it.
- **Either order with 1122:** if 1122 is done, its top-down
  controller's friction and deceleration move onto `mul_toward_zero` or
  `scale_toward_zero`, its private toward-zero helper (if it wrote one)
  goes, and its property test of a speed slowed to 0 in both directions
  stays; if not, nothing to do (1122 slows speeds with this ticket's
  products).
- **Either order with 1119:** if 1119 is done, its example dot's inertia
  moves onto `scale_toward_zero`, its `tick.ron` is re-blessed, and a
  unit test checks that the dot stops when let go moving left and moving
  up; if not, nothing to do (1119 uses `scale_toward_zero` for its
  inertia).
- **Either order with 2173:** both amend ADR-0191 and edit its
  `Status:` line. If 2173 is done, name this ticket's ADR on that line
  beside 2173's, and keep its `Fixed<16>` noise compiling under `VALID`;
  if not, nothing to do (2173 names its ADR beside this one's).
- ADR-0039: the new functions are on types that are already exhaustive
  and listed `plain` in `tools/exhaustive.ron`; nothing new is listed.

**Out (do not do):**
- Changing `Lerp` for `Fixed<F>` or `FxVec2` (2109's rule: nearest,
  halves up, as `i32`'s).
- `Fx12` and 3D (3101).
- The arena (2170, done).
- The movers and friction themselves: 1122 and 1119.
- A lint against `*` on a speed: this ticket documents the choice.

**Estimated size:** about 900 lines (code 300, tests 400, docs 200).

## Implementation steps

1. `fx.rs`: `VALID` and its uses; `mul_toward_zero` and
   `div_toward_zero`; the docs of `*` and `/`; the module docs'
   *Rounding and saturation*.
2. `angle.rs`: `sin_fx` and `cos_fx` divide by 256 toward zero.
   `vec2.rs`: `along` and `scaled` (`normalize`) round toward zero;
   `scale_toward_zero`; drop `PartialOrd` and `Ord`.
3. Tests (below), then `cargo xtask golden --bless` for `fx.ron`, and
   read each moved row against the rule.
4. The new ADR and ADR-0191's `Status:` line; the book's section and
   snippet.
5. Settle the clauses with 1122 and 1119.

## Acceptance criteria

- [ ] Each of `mul_toward_zero` and `div_toward_zero` equals the exact
      result rounded toward zero and clamped into `i32` (against
      `i128`), saturated results included (property test, 10,000 cases,
      `F` = 8 and 12).
- [ ] `(-a).mul_toward_zero(b) == -(a.mul_toward_zero(b))` and the same
      for `div_toward_zero`, for every `a` other than `MIN` whose exact
      result fits `i32` both ways (a saturated pair is `MAX` and `MIN`,
      which `-` can't mirror; the test above covers it) (property
      test, `F` = 8 and 12).
- [ ] A speed of −1 raw and one of +1 raw, each slowed by 15/16 with
      `mul_toward_zero`, are both 0 after one step; a speed of
      ±1,000 px a step slowed by 15/16 reaches 0 in both directions in
      the same number of steps (unit test).
- [ ] For each of the 256 angles and lengths 1, 100 and 10,000 px,
      `from_angle(-a, len)` is `from_angle(a, len)` with y negated, and
      `sin_fx(-a) == -sin_fx(a)` (test).
- [ ] `(-v).normalize(len) == -(v.normalize(len))` for every `v` with
      neither part `Fx::MIN`; the zero vector gives the zero vector, and
      for every other `v` the result's length is within 2 raw units of
      `len`'s absolute value (property test).
- [ ] `Fixed::<31>::ONE` and `Fixed::<31>::from_raw(1)` fail to compile
      (a `compile_fail` doctest); `Fixed::<30>` compiles.
- [ ] `FxVec2` implements neither `PartialOrd` nor `Ord`, or its docs
      say why it keeps them.
- [ ] The new ADR amends ADR-0191 §2 and §4, and ADR-0191's `Status:`
      line names it.
- [ ] `fx.ron` holds the new products' rows and passes in CI's `test`
      and `determinism` jobs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] The completion notes have a `Breaking:` line for `FxVec2`'s
      dropped `Ord` (CI's `api` job), and a `Behaviour:` line for the
      moved values of `sin_fx`, `cos_fx`, `from_angle` and `normalize`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: friction to zero in both directions; `F` = 30 at its edges.
- Property: sign symmetry and exactness of the toward-zero products;
  `normalize`'s symmetry and bound.
- Doctest: `compile_fail` for `F` = 31.
- Golden: `fx.ron` on x64, ARM64 and wasm32.

## Progress

- Steps 1–3: `VALID`, `mul_toward_zero`, `div_toward_zero`,
  `scale_toward_zero`, the sine, `along` and `normalize` toward zero,
  `FxVec2` without `Ord`; tests and `fx.ron` re-blessed (205 rows moved,
  81 new). Next: step 4, ADR-0199 and the book.

## Completion notes
