---
id: "3367"
title: "gilrs' platform facts, read from each system's controller documentation"
type: research
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3367 — gilrs' platform facts, read from each system's controller documentation

## Context

`tools/platform-facts.ron` (3365,
[ADR-0202](../../docs/adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md))
holds what each device crate a backend is built on calls on each system, the vendor's
documentation of it and the guard of each behavior the backend relies on.
`shuyi-app` reads controllers through `gilrs` and `gilrs-core`, whose entries say
`Unread("3367")`: nobody has read what they call against Windows', Linux's and Apple's
documentation of controllers. 3365 found what that costs for sound: a pad that goes
and comes back (unplugged, asleep, out of Bluetooth range) is the same moment a
player meets.

## Nick input

None.

## Scope

**In:**
- What gilrs and gilrs-core, at their locked versions, call on Windows (XInput,
  Windows.Gaming.Input), Linux (evdev, udev) and macOS (the Game Controller framework,
  IOKit HID) for a pad's arrival, its loss and its return, read from Microsoft Learn,
  the kernel's documentation and Apple's developer documentation. Which calls a
  library makes may be read from its source to know what to look up (ADR-0202);
  nothing of it is copied.
- For each behavior the backend relies on: a fact with its pages and its guards, and
  a guard written where one is missing (a test of `shuyi-app`'s pad handling over a
  pad lost and back).
- `gilrs` and `gilrs-core` as `Read` entries.

**Out (do not do):**
- SDL3 pads (2402, parked).
- Sound (3365, 3366).

**Estimated size:** about 300 lines (facts 150, tests 100, docs 50).

## Implementation steps

1. List what gilrs calls on each system for a pad's arrival, loss and return.
2. Read each in the vendor's documentation; write each fact with its pages.
3. Name or write each fact's guard.
4. `gilrs` and `gilrs-core` read; `cargo xtask check-layers` passes.

## Acceptance criteria

- [ ] `gilrs` and `gilrs-core` are `Read` in `tools/platform-facts.ron`, each fact with the vendor's page and a guard that is there.
- [ ] Each behavior the pages contradict in the backend is fixed or has its own ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a pad lost and back, as `shuyi-app` sees it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
