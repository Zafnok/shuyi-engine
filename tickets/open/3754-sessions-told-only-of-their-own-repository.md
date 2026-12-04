---
id: "3754"
title: "A session's `[shuyi-intent]` reaches only sessions on this repository whose ticket is still open, picked by `cargo xtask tickets peers`, with other repositories behind a toggle that is off by default"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3754 — Sessions are told only of their own repository's open work

## Context

3729 (done) made a session tell the others which files it starts on,
through the harness's own messaging: the `work-ticket` skill's §2 *Tell
the other sessions* says to message "each local session whose title or
branch names a ticket id of this repository", and "not one whose ticket
is already in `tickets/done/` on `main`". Nothing checks it: the session
reads `ListAgents` and picks by eye.

On 2026-12-03, working 3556, Claude was asked to "ask all running
sessions" whether they had added to a growable type. It messaged all 32
local Claude Desktop sessions:

- **merged sessions:** several whose PR had already merged on `main`
  (3361 at #808, 3596 at #810, 3751 at #812), which answered `no` about
  work that was done;
- **other repositories:** the game's (`ibasho-corp/visions-of-shuyi`)
  chats (game tickets 0265, 0334, 0528, 0537, 0877, 0935, 1311, 1333,
  1382, 1278) and chats with no ticket at all (overviews, research).

Nick, on the same day: asking the merged sessions was wrong, and asking
sessions of another folder or organization "shouldn't be enabled by
default". It is useful at times, "if someone wants a highly modular
game" (a game split over several repositories, or a game and its
engine worked at once). He wants it off for himself, and the whole of it
filed on the orchestrator's path (*Engine: studio*, `docs/ROADMAP.md`,
*The north star*).

The rule lived in a sentence, and a sentence is not a guard (`AGENTS.md`
rule 14). The class is "who a session's message reaches", and it has
three members: the harness push of today (the skill), `shuyi work
say`'s computed addressing (3730), and the hooks that deliver it (3731).

## Nick input

None. Nick decided on 2026-12-03 that other repositories are off by
default and can be turned on.

## Scope

**In:**

- **`cargo xtask tickets peers`**, in `crates/xtask/src/tickets/`
  beside `conflicts` (3568): it reads the harness's session list as
  JSON on stdin, one object a session (`name`, `cwd`, `branch`,
  `title`, `state`; any of them may be missing), and prints the
  sessions to tell, each with why, then those left out, each with why:
  - **another repository:** a session whose `cwd` is not this
    repository's root or one of its worktrees (`git worktree list
    --porcelain`), compared as paths after resolving case and slashes
    on Windows;
  - **no ticket:** a session whose branch and title name no ticket id
    of this repository (`t<NNNN>-`, `[NNNN]`, `NNNN` in the title; a
    `game#NNNN` or a game branch is not one);
  - **done:** a session whose ticket is in `tickets/done/` on
    `origin/main`, or whose branch's PR is merged or closed. `gh pr list
    --head` takes one branch, so one paged call lists every PR of the
    repository (`gh api --paginate
    'repos/<owner>/<repo>/pulls?state=all&per_page=100'`), and each
    session's branch is matched against them. A session in a listed
    repository is matched against that repository's own PRs, read the
    same way, never this one's. A branch with no PR in the list has none:
    its ticket alone says whether it is done, so an active session with
    no PR yet is told;
  - **itself:** the session named by `--me`.
  A session it can't place (no `cwd`, `gh` failing) is printed under
  its own heading, `unknown`, never told by default, and the run warns
  once.
- **The toggle: other repositories.** Off by default. A clone turns it
  on with git's own config, per user and per clone, so nothing tracked
  changes and nobody else's default moves:
  `git config --add shuyi.peers.repository <path>` (repeatable, each a
  repository's root). A session in a listed repository is told when its
  branch or title names one of that repository's open tickets (its own
  `tickets/open/`, read with `git -C <path>`), and the same three
  filters apply to it. `--all-repositories` turns the filter off for one
  run, and the output says it did.
- **`--json`** for the skill and for 3731's hooks, and the same ordering
  every run (by name, then by ref).
- **The `work-ticket` skill's §2:** *Who* uses the command: list the
  sessions (`ListAgents` in Claude Code), pipe them to `cargo xtask
  tickets peers --me <this session>`, and message only those it prints
  to tell. A user's "ask all sessions" means all of those, not every
  session `ListAgents` shows, unless they name another repository; the
  skill says so, and says how to turn the toggle on.
- **Either order with 3730:** if 3730 is done, its addressing reads
  `shuyi.peers.repository` too, and a run in a listed repository is
  addressed by the same filters; if not, write the filter as a pure
  function 3730 can call (`peers::eligible`), and add this clause's
  other side to 3730.
- **Either order with 3731:** if 3731 is done, its push through
  `SendMessage` picks its recipients with this command; if not, nothing
  to do (3731 reads this ticket's command, and gains the other side of
  this clause in this PR).

- **Either order with 3755:** if 3755 is done, its `[shuyi-fix]` lines
  go to the sessions this command prints, and the skill's text says so;
  if not, nothing to do (3755 sends them to this command's sessions).

**Out (do not do):**

- Messages between machines or clones: 3730's **Out** keeps them out.
- Changing who may message this session: a harness setting, not ours.
- A setting file in the repository for the toggle: the toggle is the
  user's and the clone's, never `main`'s.

**Estimated size:** about 700 lines (code 300, tests 280, the skill and
docs 120).

## Implementation steps

1. The filter, pure, in `crates/xtask/src/tickets/peers.rs`: the
   sessions, this repository's worktrees, its open and done ticket ids,
   the merged or closed branches and the listed repositories in; the
   verdict for each session out. No I/O in it.
2. The command around it: stdin, `git worktree list --porcelain`, `git
   config --get-all shuyi.peers.repository`, the ticket folders on
   `origin/main`, one `gh pr list` call; `--me`, `--json` and
   `--all-repositories`; its line in `cargo xtask help`.
3. The `work-ticket` skill's §2 and §3, then `pwsh -File
   scripts/sync-agent-skills.ps1`.
4. The other side of the clauses in 3730 and 3731.

## Acceptance criteria

- [ ] Given the 32 sessions of 2026-12-03 (a fixture written from this
      ticket's Context: names, folders, branches), `cargo xtask tickets
      peers` tells only those on this repository whose ticket is open,
      and lists each merged one under `done` and each of the game's under
      `another repository`.
- [ ] With `shuyi.peers.repository` set to a second repository, its
      sessions on open tickets are told, and its merged ones are not.
- [ ] A session with no `cwd`, or `gh` failing, is `unknown` and not
      told, with one warning.
- [ ] The `work-ticket` skill's §2 tells a session to pick its peers
      with the command, and says how to turn the toggle on.
- [ ] 3730 and 3731 each name this ticket in an **Either order** clause.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`peers::eligible`): one case per reason (another repository,
  no ticket, done by folder, done by a merged PR, closed PR, itself,
  unknown), a session on an open ticket told, a listed repository's
  session told and its done one not, and the order of the output.
- Unit: paths compared on Windows (`D:\a\b` and `d:/a/b` are one).
- Integration: the command over a fake `git` and `gh` (the `Fake`
  runner of `crates/xtask/src/api/tests.rs`), with the fixture above on
  stdin.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
