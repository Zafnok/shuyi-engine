---
id: "3575"
title: Every RON writer takes one LF-pinned config, and clippy refuses a bare PrettyConfig
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3575 — Every RON writer takes one LF-pinned config, and clippy refuses a bare PrettyConfig

## Context

`PrettyConfig::new()` (of `ron`) and `::default()` end lines with the
OS's line end, so a file written on Windows has CRLF. Each writer was
pinned to `\n` by hand: `storage/bundle.rs`, `font_atlas.rs`, then
2518's `to_ron`, then 2279's `sfx::to_text` after `shuyi sfx --out`
wrote mixed ends on Nick's machine (2853). Each fix tested its own
writer, so the next writer came back with the same bug (the survey in
3574). Four still write the OS's ends on `main` today:

- `crates/cli/src/template.rs:191` (`answers.ron`, which a game commits);
- `crates/cli/src/export/recipient/ledger.rs:108` (the ledger, committed);
- `crates/ui/src/profiles.rs:236` and `crates/ui/src/input/bindings.rs:494`
  (player files).

## Nick input

None.

## Scope

**In:**
- One function per layer that hands out a `PrettyConfig` with
  `.new_line("\n")` (in `shuyi-assets`, which the others may use, or
  one in each crate the layers allow: `tools/layers.ron` decides).
- Every writer in the workspace takes it, the four above included.
- `clippy.toml`'s `disallowed-methods` lists `PrettyConfig::new`
  and `PrettyConfig::default` (their full paths under `ron`), with a reason that names this
  ticket. The one function that builds the config is the one place that
  allows it, with a comment.

**Out (do not do):**
- Changing what the files hold, other than their line ends.

## Implementation steps

1. Add the function, with a test that its output has no `\r` on every
   target (`cfg(windows)` runs it for real in CI's Windows leg).
2. Move every caller (`grep -rn "PrettyConfig::" crates`) to it.
3. Add the `disallowed-methods` entries; clippy on the workspace passes.

## Acceptance criteria

- [ ] `grep -rn "PrettyConfig::new\|PrettyConfig::default" crates` finds only the one function.
- [ ] Clippy fails a new `PrettyConfig::new()` anywhere in the workspace.
- [ ] `answers.ron` and the ledger are LF on Windows (a test of each text).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the function's output has no `\r`; the four writers' texts have none.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
