---
id: "2872"
title: docs.rs shows every public feature, labelled, and CI builds each crate as docs.rs will
type: infra
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2872 — docs.rs shows every public feature, labelled, and CI builds each crate as docs.rs will

## Context

Split from 2842 at its **Split** point (steps 6–9 there): 2842 wrote the
entry points' examples and their check, this ticket what docs.rs shows.

- **docs.rs would hide most of the agent-facing API.** docs.rs builds
  default features on `x86_64-unknown-linux-gnu`, offline. No crate has
  a `[package.metadata.docs.rs]`. So shuyi-platform's `harness`, `link`,
  `heap`, `capture` and `schema`; shuyi-ui's `raster`, `schema` and
  `toy`; shuyi-assets' `png`, `golden` and the format features;
  shuyi-alloc-count's `global`; and the `shuyi` front door's `script` and
  `schema` would be missing, and nothing labels an item with the feature
  it needs.
- **The feature lists already exist.** `API_CRATES` in
  `crates/xtask/src/api.rs` holds, for each engine crate, the features
  the API gate checks (tickets 2040, 2041), with `in-house-sound` left
  out. docs.rs should show what the API gate judges, so this ticket reads
  that one list.
- **Nothing imitates docs.rs.** The `docs` gate and CI's `docs` job run
  `cargo doc --workspace --no-deps` with default features on stable, and
  `pages.yml` builds `/api/` the same way, so a broken intra-doc link in
  a feature-gated item is never seen. 2842's session ran a docs.rs
  imitation and found three: in shuyi-assets, `golden!`'s link to
  `crate::golden` is both a module and a macro; in shuyi-ui,
  `frame::onebit`'s `[`reference`]` is both a module (behind
  `onebit-reference`) and a primitive type, and resolves to the primitive
  in a default build; and `toy::grid::PIECE` links the private
  `PIECE_RGB`.
- **A copy of the whole workspace can't drop the patch.** Without the
  root's `[patch.crates-io]` of `alsa-sys` (ADR-0075), `cargo metadata`
  on the workspace fails: quad-snd's `quad-alsa-sys` and CPAL's
  `alsa-sys` both say `links = "alsa"`, and a lockfile resolves every
  optional dependency of every member. docs.rs builds one crate as the
  root of its own build, where a path dependency's unused optional
  dependencies aren't resolved: in 2842's session `shuyi-core` and
  `shuyi` resolved that way with no patch.
- **`shuyi-app` can't resolve on docs.rs at all with `in-house-sound`.**
  As its own root, its lockfile resolves `in-house-sound`'s optional
  `shuyi-sound-out`, so CPAL beside quad-snd, whatever its docs.rs list
  turns on. 2005 (its *From 3510* note) already has to settle the
  published package for `cargo package`; docs.rs adds that a package
  published with the feature's dependencies gets no docs.rs page.
- **The labels.** `#![cfg_attr(docsrs, feature(doc_cfg))]` labels items
  by their `cfg` on `nightly-2026-08-16` (`NIGHTLY` in `api.rs`): the
  old `doc_auto_cfg` is folded into it. That nightly writes "Available on
  crate features `harness` only", plural even for one feature.

## Nick input

None.

## Scope

**In:**
- `[package.metadata.docs.rs]` in every engine crate of `API_CRATES`,
  with the features of its entry, `rustdoc-args = ["--cfg", "docsrs"]`
  and `targets = ["x86_64-unknown-linux-gnu"]`. A test holds each
  manifest's list equal to its entry.
- `#![cfg_attr(docsrs, feature(doc_cfg))]` in each crate root, and
  `cfg(docsrs)` in the `check-cfg` lists (the root `Cargo.toml` and the
  four crates that repeat it: `alloc-count`, `app`, `playdate`,
  `sound-out`).
- `cargo xtask docs-rs [<crate>...]` and a CI job `docs-rs` that runs
  it: each crate documented as docs.rs will, as the root of its own
  build, offline, on the pinned nightly, with no `[patch.crates-io]`,
  warnings denied, and `Harness`'s page checked for its `harness` label.
- The three broken links fixed.
- `/api/` on the website built with the same feature lists (stable, so
  no labels): `cargo xtask docs-rs --features-flag`.
- The sound replacement's give-up (ADR-0068) still takes all of it out
  cleanly.

**Out (do not do):**
- The examples and their check: 2842 (done).
- Publishing. 2005 publishes; docs.rs builds on publish.
- Settling what the published `shuyi-app` holds: 2005's.
- Any change to the stable docs gate's command.

**Either order with 2005:** if 2005 is done, the metadata reaches
docs.rs at the next release; after it, open each crate's docs.rs page,
check that the build passed and that `Harness` shows a `harness` label,
and write what you saw in the completion notes. If not, nothing to do:
2005's first publish carries the metadata.

**From 3520 (done):** its kit features (`bots` in shuyi-core; `grid`,
`dialogue`, `cinematic` in shuyi-ui; `grid`, `dialogue` and `bots` in
shuyi-platform; the four in `shuyi`) are in `API_CRATES`, so each
docs.rs list takes them with the rest.

**Estimated size:** about 950 lines (code 700 with its tests, data 170,
docs 80).

## Implementation steps

1. **The metadata.** In each `API_CRATES` crate's `Cargo.toml`:
   ```toml
   [package.metadata.docs.rs]
   features = [ …the entry's Features::Only list… ]
   rustdoc-args = ["--cfg", "docsrs"]
   targets = ["x86_64-unknown-linux-gnu"]
   ```
   Add a test in `crates/xtask/src/api/tests.rs` that reads each manifest
   and fails when its list differs from its `API_CRATES` entry, its
   rustdoc-args or targets from those above, or an entry has no table.
2. **The labels.** `#![cfg_attr(docsrs, feature(doc_cfg))]` in each crate
   root; `'cfg(docsrs)'` beside `'cfg(coverage)'` in the five `check-cfg`
   lists.
3. **The imitation** (`crates/xtask/src/docs_rs.rs`). Copy the
   workspace's files (`git ls-files --cached --others
   --exclude-standard`) to `target/docs-rs/tree`, and drop the root's
   `[patch.crates-io]`. For each crate, make its copy the root of a
   workspace of its own: its manifest with the root's `[workspace]`
   tables (inherited fields, dependencies with their paths from the
   crate's folder, lints) added, and the repository's `Cargo.lock`
   copied beside it. Then `cargo fetch`, and `cargo +<NIGHTLY> rustdoc
   --lib --offline --locked --features <its list>` with
   `RUSTDOCFLAGS="--cfg docsrs -D warnings"` and `RUSTFLAGS=""` (so
   `shuyi-playdate` builds without `--cfg shuyi_playdate_sdk`), sharing
   one target folder. `shuyi-app`'s copy has `in-house-sound` empty and
   the optional dependencies only it names removed (a `LEFT_OUT` list
   with the reason; the feature stays declared, so its `cfg` is no
   unknown one). After shuyi-platform, check that
   `shuyi_platform/harness/struct.Harness.html` names the `harness`
   feature in a label. A failure names the crate and rustdoc's first
   error. Register the command in `main.rs`; add `gate("docs.rs",
   "docs-rs", CODE).ci_only("needs a nightly")` in `gates.rs`.
4. **The CI job** `docs-rs` in `.github/workflows/ci.yml`, like the `api`
   job: `rustup toolchain install` of the same nightly,
   `scripts/setup-linux.sh`, then `cargo xtask docs-rs`; on the `docs`
   job's filter, and in `ci-result`'s `needs`.
5. **The links.** Fix the three above: `mod@crate::golden`; `reference`
   as plain text naming its feature (a link breaks the default build,
   where the module is absent); `PIECE`'s doc without the private link.
6. **`/api/`.** `cargo xtask docs-rs --features-flag` prints one
   `--features` value for the workspace (`shuyi-core/std,…`), which
   `pages.yml` passes to its `cargo doc`.
7. **The give-up.** `tools/sound-parity/footprint.ron` gains the edits
   that keep the give-up whole: `shuyi-app`'s docs.rs list becomes its
   API list after it (`["link", "capture", "in-house-sound",
   "system-languages"]`), and the imitation's `LEFT_OUT` empties. The
   kept docs.rs line joins `KEPT` in
   `crates/xtask/src/sound_parity/give_up.rs` and the `sound-give-up`
   job's allowed lines.
8. **Docs.** The run-gates skill gets a section on the CI-only `docs.rs`
   gate, and says a feature added to `API_CRATES` is also its crate's
   docs.rs list; the docs map's rustdoc row says the same. 2005 and 3079
   get what this leaves them: 2005, that a `shuyi-app` published with
   `in-house-sound`'s dependencies gets no docs.rs page; 3079, that the
   `LEFT_OUT` entry goes with quad-snd.

## Acceptance criteria

- [ ] Each `API_CRATES` crate's `Cargo.toml` has a
      `[package.metadata.docs.rs]` whose features equal its entry, and a
      test fails when one differs. No list holds `in-house-sound`.
- [ ] CI's `docs-rs` job documents every crate of `API_CRATES` with no
      `[patch.crates-io]`, offline, on the pinned nightly, with
      `-D warnings`, and passes.
- [ ] In the `docs-rs` job's output for shuyi-platform, `Harness` carries
      a label naming the `harness` feature.
- [ ] `/api/` shows `shuyi_platform::harness` and `shuyi::script`.
- [ ] `cargo xtask sound-parity give-up` passes, and so does CI's
      `sound-give-up` job.
- [ ] The book's chapter is updated, or the completion notes have a
      `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `docs_rs.rs`: a crate's copy is a workspace of its own with its
  paths from its folder; a left-out feature is empty and its own
  dependencies go; the docs.rs table is read, and a missing one is none;
  a label is found in either number; the first error is kept; the
  features flag names every crate's list. `api/tests.rs`: each
  manifest's docs.rs list equals its `API_CRATES` entry, and the
  imitation's `LEFT_OUT` is the API check's.
- Integration: CI's `docs-rs` job over every crate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
