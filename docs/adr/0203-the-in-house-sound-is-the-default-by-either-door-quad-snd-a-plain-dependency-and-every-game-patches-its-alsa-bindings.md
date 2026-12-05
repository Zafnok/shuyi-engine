# ADR-0203: The in-house sound is the default by either door, quad-snd stays a plain dependency, and every game patches its ALSA bindings

- **Status:** Accepted; amends ADR-0068 §8 (quad-snd stays a plain dependency until 3079) and ADR-0142 (every game carries the patch, not only one that turns `in-house-sound` on)
- **Date:** 2026-12-05
- **Related tickets:** 3084 (this), 3079, 3031, 3032, 2084

## Context

ADR-0068 §5 has 3084 make `shuyi-app`'s `in-house-sound` the default, with
quad-snd still selectable and no feature named for it (§8): going back is
`default-features = false`, and §8 says quad-snd becomes "an optional dependency
named with `dep:`". Three facts of the code meet that plan:

- **An optional dependency is only ever turned on by a feature.** If quad-snd were
  optional, `default-features = false` would leave the build with no backend's
  crate, and only a feature that names it could bring it back: the feature §8
  forbids.
- **quad-snd is in every build anyway.** The workspace's macroquad keeps `audio`
  until 3079 (ADR-0068 §7), and macroquad's `audio` depends on quad-snd. So an
  optional quad-snd in `shuyi-app` takes nothing out of a build, and in particular
  never leaves a default build with one crate saying `links = "alsa"`.
- **A game reaches `shuyi-app` by two doors.** Through `shuyi`, whose dependency on
  it has default features off (the workspace's entries all do, ADR-0152), and
  directly, where `shuyi new` names it for its `link` feature with its default
  features on. `shuyi-app`'s default alone reaches only the second, and only while
  the game's `link` is on.

And with both quad-snd and CPAL in the graph, Cargo refuses a build that doesn't
patch `quad-alsa-sys` at its root (ADR-0142), on every system.

## Decision

1. **The in-house sound is `shuyi-app`'s default and `shuyi`'s.** `shuyi-app`'s
   `default` gains `in-house-sound`; `shuyi`'s `default` gains
   `"shuyi-app?/in-house-sound"`, the backend's feature named through the optional
   dependency, so `shuyi` has no feature of its own for a backend (ADR-0068 §8
   holds: no new name to keep for good).
2. **Going back is turning the default features off.** On `shuyi`, naming the rest
   of its default (`std`, `app`, `system-languages`, `grid`, `dialogue`,
   `cinematic`, `bots`); on a direct `shuyi-app`, with `default-features = false`.
   No game names either backend.
3. **quad-snd stays a plain dependency of `shuyi-app` until 3079.** The backend is
   chosen in code by `cfg(feature = "in-house-sound")` as before. This amends
   ADR-0068 §8's "optional dependency" and keeps its intent: no feature is named
   for quad-snd. `cargo test -p xtask`'s fence still fails a `shuyi-app` that makes
   it optional or loses it.
4. **A build with the default off stays off it.** `shuyi-app`'s dev-dependency on
   itself turns the default features off, or an example built with
   `--no-default-features` (the quad-snd probe) would get the in-house sound back
   through it. CI's `sound-parity` job holds it: `cargo tree` of such a build must
   not reach `shuyi-sound-out`, and its tests run there.
5. **Every game patches `quad-alsa-sys` with the engine's.** `shuyi new` writes
   `[patch.crates-io] quad-alsa-sys` into a new game's root `Cargo.toml`, from the
   engine's own source: its folder `tools/sound-parity/quad-alsa-sys-held` in a
   checkout, the same git commit or branch as the engine's crates otherwise (Cargo
   finds a package of a git source by its name). A game made before must add the
   line to move its pin past 3084 (its handoff says so). 3079 takes the patch out
   of the template with quad-snd; giving up takes it out too (the footprint).

## Consequences

- A game that moves its pin plays through the in-house mixer and CPAL with no
  change to its code, and one line in its root `Cargo.toml`.
- Going back costs a game its default list written out, not a feature name that
  could go away (2084).
- A macOS game on the default may not start before macOS 14.2, CPAL's floor
  (ADR-0142); Nick's cutoff (decision of 2026-11-29) is the M1 and 14.2, and 3359
  writes it in the package.
- `shuyi-app` and `shuyi` with their default features don't build outside a root
  that holds the patch: docs.rs and a crates.io consumer among them. The API check
  and its docs.rs imitation already build without `in-house-sound` (ADR-0075),
  and 3079 removes the need before the first release can ship quad-snd.

## Alternatives considered

- **quad-snd optional, as ADR-0068 §8 wrote:** nothing would bring it back with the
  default off but a feature named for it.
- **A feature `in-house-sound` on `shuyi` too:** a second name to keep for good,
  for what the dependency's own feature already says.
- **Turning it on in `shuyi`'s `app`:** a game could never turn it off again.
- **Making macroquad's `audio` optional, so a default build has one `links`:** that
  feature would be named for quad-snd, and removing `audio` is 3079's.
