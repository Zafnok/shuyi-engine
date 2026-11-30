---
id: "3084"
title: "Make the in-house sound backend the default, with quad-snd still selectable"
type: infra
milestone: "Engine: in-house platform"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["2573", "3032", "2397", "2234", "2275", "2378", "3087", "3088", "3089", "2044", "2046", "2047", "2049", "2050", "3320", "3351", "3348", "3350", "3360"]
nick_input: none
completed:
---

# 3084 — The in-house sound backend becomes the default

## Context

Nick asked that the sound replacement stay easily reversible
([decision](../../docs/decisions.md)), so the new default and the removal of
quad-snd are separate steps
([ADR-0068](../../docs/adr/0068-the-sound-replacement-stays-reversible-at-every-stage.md)).
This one is the switch, and undoing it is one line. 3079 waits for the game to
have run on it.

The mixer's buses and effects (3238) start with an ADR on the bus seam,
written before the mixer's public items freeze at the first release. That
seam is additive (`Params` and `Config` are `#[non_exhaustive]`, and a new
`Backend` method has a default body), so this switch does not wait for it.

**From 3032 (done):** this switch waits for 3351, Nick's decision on whether a Linux
game must start without ALSA's library, and only for the decision: neither backend
starts without it today, so the switch takes nothing away. A "yes" files the run-time
load as a ticket of its own after 3079, which waits for this one, so nothing here
waits on it.

## Nick input

None.

## Scope

**In:**
- Run the complete 2573 matrix for every required platform, with the new backend
  against quad-snd on the same corpus. Any mandatory cell not passed stops here.
- Add `in-house-sound` to `shuyi-app`'s default features; a build on quad-snd says
  `default-features = false`. No game needs to name either, so giving up leaves
  nothing in a game's files. Every migrated consumer follows.
- CI keeps recording quad-snd with every cell mandatory, beside the new default.
- Take the default-features half of 2573's fence out of
  `crates/xtask/src/sound_parity/tests.rs`, and keep the half that holds quad-snd.
- **From 3031 and 3032 (done):** a build with `in-house-sound` on needs the root
  `Cargo.toml`'s `[patch.crates-io]` of `quad-alsa-sys`, quad-snd's bindings given
  `alsa-sys`'s under their name and without `links` ([ADR-0142](../../docs/adr/0142-in-house-sound-on-linux-and-macos-quad-snds-alsa-bindings-are-alsa-syss.md)), which
  Cargo reads only from the root of a build, so a default on would ask it of
  every game while quad-snd is in the graph. Settle that first: make quad-snd
  optional, the feature's other side, so a default build has one `links = "alsa"`, or
  put the patch in `shuyi new`'s template and the game's `Cargo.toml` in this PR.
- **No feature named for quad-snd** (Nick's no breaking runs after the MVP,
  2026-11-14): a feature added here and removed by 3079 would be a breaking
  release. quad-snd becomes an optional dependency named with `dep:`, so it
  makes no feature of its own, and going back is `default-features = false`.
  **From 2084 (done):** follow the rule it wrote in ADR-0068 §8.
- Hand the game's pin move to the
  game (`engine-change`), naming what to listen for.

**Out (do not do):**
- Removing anything of quad-snd or macroquad's `audio` (3079).
- A runtime switch between backends (ADR-0068).

**Either order with 3238:** if 3238 is done, effects sound in the new
default build; say in `docs/platform-backends.md` that a build on quad-snd
(`default-features = false`) plays the dry mix, and run the matrix on the
dry mix as before; if not, nothing to do (3238 says which backends play
effects when it lands).

## Implementation steps

1. Run the matrix and record its revision.
2. Flip the default, and prove both builds pass in CI.
3. Write the handoff to the game.

## Acceptance criteria

- [ ] The complete matrix passes on the new backend, and quad-snd's still does.
- [ ] A build selecting quad-snd plays through it, proven by `cargo tree` and a recording.
- [ ] Reverting this PR alone returns every game to quad-snd with nothing else to change.
- [ ] All this PR adds is in `tools/sound-parity/footprint.ron`, and CI's `sound-give-up` job passes: giving up stays one command ([ADR-0068](../../docs/adr/0068-the-sound-replacement-stays-reversible-at-every-stage.md)).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the `sound-parity` job on both backends.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
