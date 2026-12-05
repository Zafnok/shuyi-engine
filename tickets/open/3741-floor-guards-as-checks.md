---
id: "3741"
title: "The floor's guards as checks: a hook refuses destructive git and shell commands in every session, a PR can't loosen the engine's own gates without its ticket saying so, and a worker can't end its turn on an archived ticket the lint fails"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3741 — The floor's guards, as checks

## Context

Several rules that protect the repository live only in prose today:

- **Never force-push a shared branch.** Several memories and skills say
  so.
- **Never rename the branch of an open PR**: it closes the PR
  (`work-ticket` §2).
- **Never pop the shared stash bare**: it is shared between worktrees
  and sessions.
- **Never skip the hooks or unset `core.hooksPath`** (`AGENTS.md`'s
  *Environment*).
- **Never weaken a gate to pass it** (`AGENTS.md` rule 6).

Rule 14 says a sentence is not a guard. ADR-0187 §6 puts the rules that
must hold in git hooks and the CLI, where no harness can switch them
off; a vendor hook only refuses earlier.

Ticket 2925's report (`docs/research/2925-skills-as-glue.md`, rows
59–61) found these guards as hooks in Matt Pocock's git guardrails,
gstack's destructive guard, contract stop hook and gate-config checks,
and Everything Claude Code's guards (all MIT). Their faults are worth
avoiding: substring matching (a commit message that mentions "push
--force" is refused, and `git -C x push -f` slips through), and Bash
only. Nick chose it on 2026-12-03 (`docs/decisions.md`, *which of
others' agent habits the studio's loop takes*).

## Nick input

None.

## Scope

**In:**
- **`shuyi-guard`**, a small binary crate of its own with no engine
  dependency (`publish = false`, a `tools/layers.ron` line), so it
  builds and runs when the rest of the engine or a game doesn't
  compile. A game's `cargo shuyi` alias builds the game first, so the
  guard is not reached through it: the engine's hook runs `cargo run
  -q -p shuyi-guard`, and a game's runs `shuyi-guard` from the path,
  installed once per machine from the engine's git at the game's
  pinned revision (`cargo shuyi doctor` and `shuyi new` give the line).
  It reads a hook's tool-call input
  (JSON on stdin) and splits a Bash or PowerShell command into its
  parts (`;`, `&&`, `||`, pipes, subshells). It parses each part's
  program, global options (`git -C`, `-c`) and subcommand, and refuses:
  - a forced push (`--force`, `-f`, `+refspec`, `--force-with-lease`)
    to any branch on a remote, whether or not it has a PR: the
    post-commit hook's merge mending means a push never needs force;
  - `git branch -m` or `-M` on a branch that has an open PR (`gh`, with
    a cached answer);
  - a bare `git stash pop` or `git stash drop` (`apply <sha>` is
    allowed);
  - `--no-verify` on a commit or push;
  - anything that unsets or changes `core.hooksPath`: `git config`, a
    `-c core.hooksPath=…` global option on any git command, and the
    `GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT`/`KEY_n`/`VALUE_n`
    environment forms, each with a test;
  - `git reset --hard` and `git clean -f` outside a scratch folder.

  It **fails closed** on input it can't parse, and names the rule and
  the allowed form in its message. When the hook can't find
  `shuyi-guard`, can't build it (`cargo run` exits 101), or the guard
  crashes, it blocks the tool call: the hook turns every failed guard
  run into the harness's blocking exit code (2 in Claude Code; any
  other code is reported and the call runs anyway) and prints the
  cause and the install line. Tests feed the hook with the binary
  missing and with a guard that fails to build, and check the call is
  blocked each time. A test runs the guard in a game whose code doesn't
  compile.
- **The hook, per harness,** from 3731's capability matrix
  (`harnesses.ron`):
  - Claude Code: a `PreToolUse` entry on `Bash|PowerShell` in
    `.claude/settings.json`, beside `pr-size`;
  - Codex and Cursor: their own pre-tool hook where the matrix shows
    one that can refuse a shell call, checked against their docs on
    the day;
  - a harness with none is not covered by the command guard. `AGENTS.md`
    says so by name, and only the pre-push fallback applies there.
- **A git-side fallback** in `scripts/git-hooks/pre-push`: it refuses
  any update whose remote commit is not an ancestor of the pushed one,
  on every branch. Git skips it on `git push --no-verify`, which only
  the command guard refuses, so a harness without the guard can still
  force a push with that flag; this fallback covers the plain
  `--force`. A new branch (the remote id all zeros) passes; deleting `main`
  is refused. Tests cover a new branch, a fast-forward, a forced
  update and a deletion.
- **`run-gates` no longer suggests `--no-verify`.** A work-in-progress
  push on a `t<NNNN>-` branch whose ticket is still open gets its own
  path: an environment variable the pre-push hook reads, which skips
  only the ticket's not-yet-done check and still runs every other gate.
- **A PR can't loosen the engine's own gates.** A check in `cargo xtask
  gates --fast` and in CI fails a PR that changes the engine's gate
  configuration, unless the PR's ticket names the change in its Scope:
  - `crates/xtask/src/gates.rs` thresholds;
  - `clippy.toml` and `deny.toml`;
  - `.github/zizmor.yml`;
  - `tools/sonar-triage/policy.jsonc`;
  - the lint levels in `Cargo.toml`.

  A change that only tightens passes.
- **A worker's stop.** A `Stop` hook runs on a session whose branch's
  ticket is in `tickets/done/`. It runs the ticket lint on that one
  ticket (completion notes, `Guard:`, `Follow-ups:`, no `## Progress`,
  unticked boxes' destinations). On failure it blocks the stop once,
  naming what is missing; the second stop goes through.

**Out (do not do):**
- A game template's own list of gates: 2033 keeps it.
- The template's copy of the guard hook and the pre-push check: 3719,
  which waits for this ticket.
- Delivering session messages through hooks: 3731.
- Denying edits outside a ticket's predicted footprint: footprints are
  predictions, and 3703's claims grow on first write.

**Estimated size:** about 850 lines (code 400, tests 350, skills and
docs 100).

## Implementation steps

1. The command splitter and parser for Bash and PowerShell; the rules;
   failing closed.
2. Tests: for each rule, a refused form, an allowed form, and a commit
   message that mentions it, fed as hook JSON.
3. The hook entries; the pre-push fallback; the work-in-progress path,
   and `run-gates`' text.
4. The gate-configuration check.
5. The worker's `Stop` hook.
6. `sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] `git -C sub push -f`, `git push origin +main` and `git push
      --force` are refused. `git commit -m "never push --force"` and
      `git stash apply 1a2b3c` pass.
- [ ] `git stash pop` and `git commit --no-verify` are refused, in Bash
      and in PowerShell.
- [ ] Input that doesn't parse is refused, not passed.
- [ ] A work-in-progress push on an open ticket's branch works without
      `--no-verify`, and still runs the other gates.
- [ ] A PR raising a threshold in `gates.rs` fails the check unless its
      ticket names the change; a PR lowering it passes.
- [ ] The `Stop` hook blocks once on a done ticket with no `Follow-ups:`
      line, and lets the second stop through.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the splitter and each rule, as above.
- Integration: the hook fed sample JSON payloads; the gate check over a
  fixture diff.

## Progress

- Steps 1–2: `crates/guard` (`shuyi-guard`): the Bash and PowerShell
  splitters, the rules, failing closed; `scripts/guard-hook.sh`; tests of
  each rule and of the hook (missing, unbuildable, crashing guard; a game
  that doesn't compile). `layers::TOOLS` keeps it off the publish and API
  lists.
- Step 3: the hook in `.claude/settings.json`, `.codex/config.toml` and
  `.cursor/hooks.json`; `scripts/git-hooks/forced-updates` and its test;
  `SHUYI_WIP_PUSH=1` (`gates --fast --wip`, `ticket-lint --wip`);
  `run-gates` and `AGENTS.md`. Size past 3,000 lines: steps 4–5 (the
  gate-configuration check, the `Stop` hook) move to a new ticket.
  Next: that ticket, then the notes and the archive.

## Completion notes
