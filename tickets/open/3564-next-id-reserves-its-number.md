---
id: "3564"
title: "next-id --reserve takes a ticket id or an ADR number with a git ref no other session can take"
type: infra
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3564 — next-id reserves the number it gives

## Context

`cargo xtask next-id` (2052, `crates/xtask/src/ids.rs`) finds a number
neither `origin/main`, this checkout nor an open PR has taken. It reserves
nothing: two sessions that ask before either opens a PR get the same
number. The study of 2026-11-28 counted 69 renumber commits in all of the
history (21 of them ADR renumbers), and 10, 8 and 6 on 2026-11-26, 27 and
28, more than before 2052 landed, as more sessions ran at once. The
`work-ticket` skill's renumber step after each merge of `main` exists
because of this.

**From 3592 (done):** 2164 and 2503 both merged an ADR-0183 on
2026-12-01. Both PRs had renumbered from 0182 a minute apart, each
running `next-id adr` while the other's push still showed 0182, and the
later PR merged on a CI run older than the other's merge. Since 3565 the
ADR index's table no longer conflicts, so nothing makes a PR that adds
an ADR merge `main` again before it lands, and `main` requires no
up-to-date branch (decision of 2026-11-28). The reservation this ticket
builds is the guard 3592 left for ADR numbers: with it, those two
renumbers could not have taken one number.

A git ref is an atomic lock: `git push --force-with-lease=<ref>: origin
<sha>:<ref>` (an empty expected value) fails when the ref already exists.
So a number is reserved by pushing `refs/shuyi/ids/<kind>/<n>`.

**Contract and pack versions are not in this ticket, on purpose.** The
contract gate (`crates/xtask/src/contract.rs`, ADR-0150) requires
`VERSION` to be exactly the base's plus one when the schemas break, and
unchanged otherwise. A version reserved ahead (64 while `main` is 62)
fails it, and whether an item breaks the contract is not known when it
starts. The pack version is a sequence of the same kind. Versions are
assigned when an item lands (3704). Until then the `versions.json`
race (8 of 8 concurrent pairs that touched it conflicted) stays, fixed by
hand as today.

This is the north star's first piece (`docs/ROADMAP.md`, *The north
star*): ids are reserved when work starts.

## Nick input

None.

## Scope

**In:**
- `--reserve` on both kinds: after choosing the number, push
  `refs/shuyi/ids/<kind>/<n>` (`ticket/3552`, `adr/0170`) with the empty
  lease, at a commit made for this reservation (`git commit-tree` of the
  empty tree, no parent, its message naming the ref, the branch and a
  random nonce), never `HEAD` itself: two sessions at one `HEAD` would both see
  the push as up to date. `--porcelain` output that reports the ref up
  to date counts as lost (ADR-0187 §1). A lost race takes the next
  number and tries again, at most five times.
- Both kinds read the reserved refs (`git ls-remote origin
  'refs/shuyi/ids/*'`) as taken, with or without `--reserve`.
- Pruning: each `--reserve` deletes the reserved refs of its kind whose
  number is on `origin/main` (a ticket file or an ADR file with it).
  A reserved number never used stays reserved; numbers are never reused
  anyway (`tickets/README.md`).
- A push refused for any reason but a lost race (no rights, offline)
  prints the number with the warning `not reserved: <reason>` and exits 0,
  as `next-id` does today when `gh` fails.
- A small `crates/cli/src/refs.rs` (`shuyi_cli::refs`, as
  `shuyi_cli::worktrees` is shared; `xtask` already depends on
  `shuyi-cli`): `reserved(root, prefix)`, `create(root, ref) ->
  Result<Created, Lost>` (a commit of the empty tree with no parent,
  its message naming the ref, the branch and a nonce: no file is
  published; ADR-0187 §1) and `delete(root, ref, own)` (a lease on its
  own commit), which 3572 and 3703 reuse.
- Docs: the `write-ticket` skill's step 2 and the `work-ticket` skill's
  ADR step use `--reserve`; the renumber step stays for numbers taken
  without one and for contract and pack versions.

**Out (do not do):**
- Contract and pack versions: assigned at landing, 3704 (ADR-0150).
- Claims on tickets: 3572.
- One file per `versions.json` entry: it removes the textual conflict but
  not the sequence one; 3704 decides with the queue in hand.
- Any change a game sees: `next-id` is the engine repository's tool.

**Estimated size:** about 650 lines (code 230, tests 320, docs 100).

## Implementation steps

1. Push one test ref to `origin` by hand and delete it, to check that no
   ruleset refuses `refs/shuyi/*`. Write what happened in the completion
   notes; if refused, stop and write a ticket for a fallback (a GitHub
   issue counter) instead.
2. `crates/cli/src/refs.rs` as **In** says, running `git` with
   `Command`, as `ids.rs` runs `gh`.
3. `ids.rs`: `parse` reads `--reserve`; `run` reads the reserved refs into
   the taken set; `reserve` creates the ref, retrying on `Lost`, and
   prunes.
4. `crates/xtask/src/main.rs`: the usage text names the flag.
5. The two skills, then `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] Two `next-id ticket 35 --reserve` runs against one remote get two
      different numbers, and both refs exist.
- [ ] Two `next-id adr --reserve` runs get two different numbers.
- [ ] A number reserved by a ref is skipped by a later run without
      `--reserve`.
- [ ] A lost race retries with the next number; a sixth loss fails with a
      message naming the refs.
- [ ] A push refused for lack of rights prints the number and `not
      reserved`, exit 0.
- [ ] A reserved ref whose number is on `origin/main` is deleted by the
      next `--reserve` of its kind.
- [ ] `next-id` without `--reserve` and with no reserved refs prints what
      it prints today (a test on a fixed tree).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ids.rs`): parsing the flag; the taken set with reserved numbers.
- Integration (`refs.rs`): a bare repository in a temporary folder as the
  remote, two clones; create, lose a race, retry, prune, delete. No
  network.

## Completion notes
