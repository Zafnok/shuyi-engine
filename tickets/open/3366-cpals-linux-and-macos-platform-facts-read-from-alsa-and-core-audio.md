---
id: "3366"
title: "CPAL's Linux and macOS platform facts, read from ALSA's and Apple's documentation"
type: research
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3366 — CPAL's Linux and macOS platform facts, read from ALSA's and Apple's documentation

## Context

3365 found that the Windows sound output was built from CPAL's documentation alone.
CPAL's says a stream on the default device "may follow it or may be lost"; Microsoft's
documentation says what CPAL 0.18's default device is on Windows (automatic stream
routing through `ActivateAudioInterfaceAsync`), and its own test of it is a player's
unplugging headphones. Nobody read it, and the output went silent at a replug.
`tools/platform-facts.ron` now holds, for each device crate, what it calls on each
system, the vendor's page and the guard of each behavior the backend relies on
([ADR-0202](../../docs/adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md)),
and `cargo xtask check-layers` fails a crate read at another version than locked.

CPAL's Windows facts are there. Its Linux and macOS ones aren't: the entry says
`unread: [("linux", "3366"), ("macos", "3366")]`. ADR-0142 (Linux) and 3360 (macOS)
cite no vendor page, the same gap.

## Nick input

None.

## Scope

**In:**
- What CPAL 0.18.2 calls on Linux (ALSA's `default` PCM through `alsa`) and on macOS
  (Core Audio's default output device through `coreaudio-rs` and `objc2-core-audio`)
  for a stream's open, its loss and a default that changes, read from the ALSA
  library's API reference and Apple's developer documentation. Which calls a library
  makes may be read from its source to know what to look up (ADR-0202); nothing of it
  is copied.
- For each behavior the backend relies on: a fact in `tools/platform-facts.ron` with
  its pages and its guards (the `device-loss` cells, tests in `crates/sound-out`), and
  a guard written where a behavior has none.
- A behavior the pages contradict in the backend: fixed here if small, or its own
  ticket.
- CPAL's entry's `unread` emptied.

**Out (do not do):**
- Windows (3365 read it).
- Controllers (3367).

**Estimated size:** about 250 lines (facts 120, tests 80, docs 50).

## Implementation steps

1. List what CPAL 0.18.2 calls on Linux and macOS for a stream's open, its errors and
   the default device.
2. Read each in ALSA's and Apple's documentation; write each fact with its pages.
3. Name or write each fact's guard.
4. Empty `unread`; `cargo xtask check-layers` passes.

## Acceptance criteria

- [ ] CPAL's entry in `tools/platform-facts.ron` has its Linux and macOS facts, each with the vendor's page and a guard that is there, and no `unread`.
- [ ] Each behavior the pages contradict in the backend is fixed or has its own ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a guard written for a behavior that had none.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
