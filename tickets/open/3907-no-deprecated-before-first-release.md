---
id: "3907"
title: "The first release ships no `#[deprecated]` item: `api-text --check` fails one in a crate never released, and the spelling check says to rename with a `Breaking:` line"
type: bug
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3907 — The first release ships no `#[deprecated]` item, and the spelling check says to rename

## Context

Found by the retro of PRs #720–#830 (2026-12-04).

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
§4 (3556, #817) amends ADR-0170 §2: **before the first release a rename
keeps no alias.** A rename is a `Breaking:` line and a `migration`
block, and the old name goes in the same PR. 3556 deleted 3442's UK
aliases and 2226's `english` aliases, and ADR-0195's *Consequences* say
"no item ships deprecated".

**The fix didn't hold as a guard; it lived in prose.** 3556's criterion
was a one-off `git grep -n '#\[deprecated' crates`, and the
`work-ticket` skill got a sentence (`.claude/skills/work-ticket/SKILL.md`,
§3: "a rename keeps no deprecated alias (ADR-0195)"). Nothing fails a
new `#[deprecated]` item. Worse, the one check that reads deprecations
still asks for one:

- `crates/xtask/src/api_text.rs:381` `spellings` skips every
  `#[deprecated]` item (lines 384–386), so a UK name behind
  `#[deprecated]` passes.
- `crates/xtask/src/api_text.rs:402` tells the session that meets a UK
  name: "keep `{name}` one release as a `#[deprecated]` alias
  (ADR-0170)". That is the fix ADR-0195 §4 forbids before the first
  release.
- The module's docs (`api_text.rs:20-23`) and ADR-0170 §4 describe the
  check the same way.

`rg -n 'deprecated' crates/xtask/src` on 2026-12-04 finds no check that
refuses a `#[deprecated]` item; `rg -n '#\[deprecated' crates` finds
none in the code today, so the guard can land with nothing to fix.

The class: any public item marked `#[deprecated]` in an engine crate
that has never been released. A UK spelling is one way in; a rename of
any other kind (2226's `english` was one) is another.

**Last fixed:** 3556 (#817), which removed the aliases and left no
guard. 2005's policy, *Deprecate where a forwarder is cheap*
(`tickets/open/2005-the-first-release-on-crates-io.md`, about line
185), starts with the first release, and this ticket keeps it working
after then.

**Where it runs.** `cargo xtask api-text --check` runs in CI's `api`
job (`.github/workflows/ci.yml`, *Check the other engines' words
against the API*), on the nightly, with the rustdoc indexes
(`crate::rustdoc_index::Index`, whose items carry `deprecated`) that
`spellings` already reads. That job checks out with `fetch-depth: 2`,
so it has no tags of its own. Release tags are `vX.Y.Z`
(`crate::changelog::is_release_tag`).

## Nick input

None.

## Scope

**In:**
- **`deprecations(indexes: &[Index], released: bool) -> Vec<String>`**
  in `crates/xtask/src/api_text.rs`, called from `run`'s
  `Options::Check` beside `spellings`. While `released` is false, each
  public item with `deprecated: Some(_)` is an error, one a path (as
  `spellings` names paths): "`{path}` is `#[deprecated]`, but no
  release has shipped it: delete it, and write a `Breaking:` line with
  a `migration` block (ADR-0195 §4)". While `released` is true it
  finds nothing (ADR-0170 §2 and 2005's policy hold).
- **`released`**: whether any `vX.Y.Z` tag exists on `origin`, read
  with `git ls-remote --tags origin` (works in a shallow checkout) and
  `is_release_tag`. A local run that can't reach `origin` falls back to
  `git tag --list` and says so on stderr. A run that can do neither
  fails: it never counts as "released".
- **The spelling message** (`api_text.rs:402`) depends on `released`:
  before the first release, "rename it to `{us}` and write a
  `Breaking:` line with a `migration` block; before the first release
  no alias is kept (ADR-0195 §4)"; after it, today's text. The struct
  field message keeps its text.
- **`spellings` stops skipping deprecated items before a release**:
  with `released` false, a UK name behind `#[deprecated]` is named by
  both checks (the rename and the deprecation).
- **Docs:** the module docs of `api_text.rs` (lines 20–23) say both
  checks. ADR-0195's `Status:` line adds "§4 held by `cargo xtask
  api-text --check` (ticket 3907)", as ADR-0039's names what holds it;
  its decision text is unchanged (the `write-adr` skill).
- **For the game:** nothing changes. No public item changes; the check
  only fails a future PR.

**Out (do not do):**
- After the first release, checking that a deprecated alias is removed
  one release later: 2005's policy, and 2523's `shuyi upgrade`
  migrations, own what happens after a release.
- File keys in the UK spelling (`colour:`): ADR-0170 §3 keeps them.
- Any change to `tools/exhaustive.ron` or `tools/constructors.ron`
  (3901–3904).

## Implementation steps

1. Read `crates/xtask/src/api_text.rs` (`spellings`, `run`),
   `crates/xtask/src/rustdoc_index.rs` (`Item::deprecated`),
   `crates/xtask/src/api_text/tests.rs` (`spelled`, `index`) and
   `crates/xtask/src/changelog.rs` (`is_release_tag`).
2. Write `released(root, runner)` with the `Runner` the module already
   takes, so the tests give it the git output.
3. Write `deprecations`, make `spellings` take `released`, and call
   both in `run`.
4. Update the module docs and ADR-0195's `Status:` line.
5. Run `cargo xtask api-text --check` locally (it has nothing to fail
   today) and the gates.

## Acceptance criteria

- [ ] A test index with a `#[deprecated]` function, `released` false:
      `deprecations` names its path and ADR-0195 §4; with `released`
      true, it names nothing.
- [ ] A test index with a `#[deprecated]` item whose name holds a UK
      spelling, `released` false: `spellings` names it, and its message
      says to rename with a `Breaking:` line and keep no alias; with
      `released` true, the message is today's and the deprecated item
      passes as today.
- [ ] `released` is true for `git ls-remote` output holding
      `refs/tags/v0.1.0`, false for one holding only `refs/tags/nightly`
      and `refs/tags/v1.2`, and the run fails when both git commands
      fail (tests through the `Runner`).
- [ ] `cargo xtask api-text --check` passes on `main` today.
- [ ] The completion notes' `Guard:` line names `deprecations` and the
      tests above.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `deprecations` before and after a release; `spellings`' two
  messages and its deprecated item before a release; `released` from
  `ls-remote` output, from the local fallback, and when both fail.
- Property: none.
- Snapshot / integration: none (CI's `api` job runs the check).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
