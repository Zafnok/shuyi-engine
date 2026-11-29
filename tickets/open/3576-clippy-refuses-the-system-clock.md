---
id: "3576"
title: Clippy refuses the system clock where the frame clock is meant
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3576 — Clippy refuses the system clock where the frame clock is meant

## Context

2321 moved the frame pacer to a monotonic `Instant`, because
`miniquad::date::now` reads the system's time, which can jump. Its
reason lived in its completion notes. 3063 then built `PerfClock::Real`,
documented as never going back, on macroquad's `get_time()`, which is
the same system time, and the frame's `now` read it too; 3067 moved all
three to `pacing::seconds()`. Nothing stops the next new path from
calling `date::now()` again (the survey in 3574). `crates/app/examples/sound_probe.rs`
still calls it directly.

## Nick input

None.

## Scope

**In:**
- `clippy.toml`'s `disallowed-methods`: `miniquad::date::now` and
  `macroquad::time::get_time` (and its re-export, if clippy needs the
  path it is called by), each with a reason naming `pacing::seconds()`.
- The one place that may read them (the web build's clock in
  `pacing`, until 3068 replaces it) allows it with a comment.
- `sound_probe.rs` moves to `pacing::seconds()`, or allows it with why.

**Out (do not do):**
- The web build's own monotonic clock: 3068.

## Implementation steps

1. Add the entries; run clippy on the workspace and the examples.
2. Fix or allow each hit, with why.

## Acceptance criteria

- [ ] A new `date::now()` or `get_time()` outside the allowed place fails clippy.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond clippy: the entry is the guard.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
