# Kept fuzz inputs

Inputs the fuzz job (`.github/workflows/fuzz.yml`, ticket 2020, ADR-0172)
once crashed with, kept after the fix so the crash can't come back. Each
folder is a target of the fuzz crate (`fuzz/`): `formats/`, whose every
file every format of the fuzz registry reads (`shuyi_assets::fuzz::formats`).

`cargo test -p shuyi-assets --test it fuzz` replays every file on stable,
everywhere `cargo test --workspace` runs; the fuzz job also starts from
them.

A file is the input as the job uploaded it, minimized with `cargo fuzz
tmin` when that works. Name it in lowercase words joined by `-`, after the
bug ticket that fixed it (`2391-deep-ron-nesting`), with no extension.
`formats/empty` is the input the folder started with.
