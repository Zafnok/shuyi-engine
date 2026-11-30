---
id: "3726"
title: "MCP `start` with `replay: true` rebuilds the game and plays the session's steps again on the new build, saying where it first differs"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["2357", "3414", "3724"]
nick_input: none
completed:
---

# 3726 — MCP `start` replays the session on a new build

## Context

[ADR-0177](../../docs/adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md)
makes code reload a rebuild that replays the session to the same moment,
playing on past the first difference (2905,
`docs/research/2905-code-reload.md`, *The MCP session*). 3724 builds it
for the desktop's window.

An agent's loop is: start a session, step it, change the game's code,
look again. The MCP server (ADR-0031) launches the game's tool program
with cargo at `start`, and every session tool talks to that program until
the next `start`. Two open tickets bring the pieces:

- **3414** records a fingerprint of the game's code at `start` and marks
  a later answer `stale: true`, with a limit naming the changed files and
  telling the agent to call `start` again. Its Out leaves rebuilding and
  replaying to 2905's option 1, which is this ticket.
- **2357** makes the host keep the steps the session ran, in order, in
  `Live` (`crates/cli/src/mcp/host.rs`): each `step`'s script and idle
  frames, as a tree of branches, for `seek`, and `steps { branch }`
  answers a branch's steps as one `Script`.

Calling `start` again today starts over: the agent steps back to where it
was by hand, and can't tell where the new code first played differently.

## Nick input

None.

## Scope

**In:**
- **`start`'s input gains `replay: bool`** (false by default; its
  schema `session.start.input.json`, a line in
  `crates/cli/schemas/versions.json`). With `replay: true` and a session
  running:
  1. the server asks the running host for what it played: the session's
     start (its options or its record, `Live::start` and
     `Live::session`) and the steps of the branch the session is on, with
     each step's end frame and the `shuyi_core::state_hash` of the
     scene's data after it (a new answer of the host; the host keeps the
     hash beside each step it keeps for 2357);
  2. it stops that host, builds the game's tool program again and starts
     it with the same start, as `start` does;
  3. it plays the same steps in order on the new build, all of them, and
     compares each step's hash with the old one's;
  4. it answers as `start` does after those steps, plus `replayed`: the
     `steps` and `frames` played, and `first_difference`, the first step
     whose hash differs (its index, its end frame, both hashes), or
     `null`. A difference never fails the answer (ADR-0177 §2).
- With `replay: true` and no session running, `start` starts as without
  it, with a limit saying there was nothing to replay. `replay` with
  `link` (a session over the live link) is refused with `SH0001`, as
  `reset` is there.
- **The stale limit says it.** 3414's limit ("call `start` again") names
  `start` with `replay: true`.
- A session started from a record (2519's `session`) replays its record
  first with `Check::PlayOn` (3724), then the steps.
- The server's `run` (3467) rises as after a `start`, and the host's
  cursors start fresh, so the next `"new"` answer carries the whole
  scene.
- **Docs:** `docs/contract.md`, *The MCP server*'s table (`start`'s
  `replay`) and a paragraph on what it answers;
  `site/content/learn/book/tools-for-agents.md` says it in a sentence.

**Out (do not do):**
- the desktop's window: 3724; the web: 3725;
- replaying the session's other branches: only the one it is on;
- a rebuild started by the server on its own when it finds the build
  stale: the agent asks, with `replay: true`.

**Estimated size:** about 900 lines (code 350, tests 400, docs and
schemas 150).

## Implementation steps

1. Read ADR-0177, 3414's fingerprint and stale limit, 2357's kept steps
   in `Live` and its `steps`, `crates/cli/src/mcp/server.rs` (`start`,
   `answer_of`) and `host.rs` (`start`, `step`).
2. The host's new answer: the start, the branch's steps, each with its
   end frame and hash.
3. `replay` in `start`'s input; the server's sequence; the `replayed`
   answer.
4. The record's replay with `Check::PlayOn` for a session from a record.
5. Schemas, `versions.json`, `docs/contract.md`, the book's sentence.

## Acceptance criteria

- [ ] An MCP session test (`crates/cli/src/mcp/tests.rs`, the `InProcess`
      host, two builds faked by two `GameTools` that differ in one rule):
      `start`, three `step`s, then `start` with `replay: true` on the
      second build plays the three steps and answers `replayed` with the
      first step that differs; on the same build it answers
      `first_difference: null` and the scene the third step answered.
- [ ] `replay: true` with no session running starts as without it, with
      the limit.
- [ ] `replay: true` over the link is `SH0001`.
- [ ] 3414's stale limit names `start` with `replay: true`.
- [ ] The schemas have their line in `versions.json`, and
      `contract::VERSION` rose only for a break (`cargo xtask contract`
      passes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the host's answer of its steps and hashes; `start`'s input with
  and without `replay`.
- Snapshot / integration: the MCP session tests above; the schema
  snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
