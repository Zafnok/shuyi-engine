---
id: "3368"
title: "A press heard before its pad's arrival doesn't panic gilrs on Windows"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3368 — A press heard before its pad's arrival doesn't panic gilrs on Windows

## Context

3367 read what gilrs 0.11.2 and gilrs-core 0.6.8 call on Windows against
Microsoft's documentation (`tools/platform-facts.ron`,
[ADR-0202](../../docs/adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md)).
Microsoft's `RawGameController.RawGameControllers` "is initially empty and
will not list raw game controllers even if they are already connected", and
is complete "after a short period". Whether `RawGameControllerAdded` fires
for a controller connected before the start, and when, is not documented.

gilrs-core's thread lists `RawGameControllers` every 8 ms and sends each
controller's reading changes, whether or not its `RawGameControllerAdded`
came. `Gilrs::handle_event` makes the pad of a controller it doesn't know
when such a reading arrives, and returns the button's event under a new id.
gilrs (`Gilrs::next_event_priv`) then looks up that id in `gamepads_data`,
which only grows at a `Connected` event, and the index panics. A player who
presses a button on a pad plugged in before the game started, in the moment
between the pad being listed and its `RawGameControllerAdded`, crashes the
game in `shuyi-app`'s `pads::native::Source::read`.

This was found by reading. Nobody has seen it happen, and how wide the window
is on real hardware is not known.

## Nick input

None.

## Scope

**In:**
- Make the case happen, or show from Microsoft's documentation or a run
  that it can't (a controller plugged in before the start, pressed as soon
  as the window opens, many times). Record which.
- If it can happen: `shuyi-app` doesn't crash, and the pad is heard once
  gilrs makes it. That happens here, in this repository (AGENTS.md rule 12):
  a guard in `pads::native` that drops the event, or a patched gilrs pinned
  here.
- A guard that fails if it comes back, and the fact's `relied_on` in
  `tools/platform-facts.ron` saying what holds.

**Out (do not do):**
- A PR or an issue on gilrs (AGENTS.md rule 12).
- Replacing gilrs.

**Estimated size:** about 120 lines.

## Implementation steps

1. Try to make it happen on Windows with a pad.
2. Fix it in `crates/app/src/pads/native.rs`, or record why it can't happen.
3. Name the guard in gilrs' Windows fact in `tools/platform-facts.ron`.

## Acceptance criteria

- [ ] A press heard before its pad's `RawGameControllerAdded` doesn't crash a game, or the completion notes show why it can't happen.
- [ ] gilrs' Windows fact in `tools/platform-facts.ron` names the guard.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a reading's event for a pad gilrs hasn't made yet doesn't panic `shuyi-app`'s pad source, if the fix is there.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
