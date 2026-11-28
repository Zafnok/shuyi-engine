---
id: "3554"
title: "A split keeps its finished work, and a done ticket's title says only what shipped, along with three skill fixes"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3554 — A split keeps its finished work, and a done ticket's title says only what shipped, along with three skill fixes

## Context

Found by the retro of PRs #489–#680 (2026-11-28). Four small process
faults, each seen more than once in that window, and each fixed by a
rule in a skill or the ticket lint.

1. **A split threw away finished work.** The `work-ticket` skill's size
   rule (`.claude/skills/work-ticket/SKILL.md`, *Watch the size*, about
   lines 141–147) says a `Size:` line's reason "is one the parts
   couldn't land apart, not that the work is done". 3503 (#594) had
   changed `Grid::top_down` and `SfxDef::new`, tested, and then put them
   back to get under the line (its notes: "changed, then put back",
   `tickets/done/3503-constructors-take-no-neighbouring-numbers.md`,
   about line 219). 3537 (#601) wrote them again, and moved its perf rows
   to 3539 "with the shapes this ticket had given them". About 4,300
   lines over three PRs for one rule, and #606 at +3,206 landed with a
   `Size:` line anyway.
2. **A done ticket's title promises what was split off.** When a split
   moves part of the scope to another ticket, the title still names it,
   and the PR's title (`[NNNN] <ticket title>`, `work-ticket` §6) copies
   it. `cargo xtask changelog` builds each release's entries from the
   done tickets' titles (`crates/xtask/src/changelog.rs`, `title:
   front.title`, about line 221), and the change feed lists each commit's
   squash subject (`crates/xtask/src/changes.rs`, about line 504), so both
   say a feature shipped that didn't. Found in the window:

   | Ticket | Title names | Went to |
   | ------ | ----------- | ------- |
   | 2520 | frames named from the debug file | 3441 |
   | 2739 | the arcade template part (and its skill) | 2787 |
   | 3412 | the API in its search, and the skills and Learn pages served as resources | 3413 (`HitKind` has no `Api`, `crates/cli/src/contract/docs.rs`, about lines 42–51) and 3434 |
   | 3438 | one spelling of identifiers, the US names | 3442 |
   | 2260 | a skin that composites and colours it | 2284 |
   | 2614 | a client that follows it | 2621 |
   | 3049 | web icons and the web title | 3354 |
   | 2349 | a language's own copies of files | 2278 |

   The ticket lint makes it worse: it asks a done ticket's undone
   criterion to be written `- [x] ~~…~~ (not done: why)`
   (`check_done_boxes`, `crates/xtask/src/tickets.rs`, about lines
   756–774), a ticked box. 130 such lines are in 66 done tickets today
   (`grep -h '^\s*- \[x\] ~~' tickets/done/*.md | wc -l`), and 3438 has a
   form of its own (`- [x] **Split off to 3442:** …`). A reader, human or
   agent, counts the ticks.
3. **A one-token Sonar rule was split in 25s.** `tools/sonar-triage/
   sonar-triage.ps1` cuts any batch over `-MaxFindingsPerIssue` (25) into
   a parent and parts (`Split-Batch`, about lines 366–400; the
   `sonar-triage` skill, about line 30; `tools/sonar-triage/README.md`,
   about lines 39 and 56–61). For a rule whose fix is one token per
   finding, that made three PRs (#652, #653, #656) and two racing agents
   commenting on #124. #656 had no `Closes #648`, so #648 is still open
   though fixed, and the parent #124 was closed while parts were open.
   The `sonar-fix` skill (about lines 68–70) says a part's PR closes "the
   parent too, if this was its last open part", but not how to tell.
4. **An unpark question offered only the unpark.** Nick unparked 2602
   (the hosted preview, `docs/decisions.md`, 2026-11-23) to reach the
   removal of the research scripts (2093, after 3083, after 2602), told
   building it "costs nothing". About 4,200 lines later, 2093 was cut
   loose from 3083 (decision of 2026-11-25), so the server has no
   consumer. The `ask-nick` skill has no rule for a question whose
   outcome sits behind a parked chain.

## Nick input

None.

## Scope

**In:**

- **(a) The split keeps finished work.** `work-ticket`, *Watch the
  size*: code that is finished and tested past the split point is never
  reverted. It either lands in this PR with a `Size:` line (that it is
  finished and tested is then a reason), or moves unchanged to a stacked
  PR of the follow-up ticket (a branch off this one, opened after it). A
  part not yet written moves to the follow-up ticket.
- **(b) A done title says only what shipped.**
  - `work-ticket` §5 (archiving): when a split or a deviation moves scope
    out, the ticket's `title:` and its `# NNNN — …` heading drop it, and
    the PR's title follows.
  - The ticket lint (`check_done_boxes`): a done ticket's criterion that
    wasn't done is `- [ ] … (not done: …)`, unticked. A `- [x]` line
    whose text starts with `~~` fails, as does `- [x] **Split off`. A
    `- [ ]` line without `(not done:` fails, as today. For the ticket the
    PR moves to `done/` (`--pr-branch`, beside `check_follow_ups_line`),
    the `(not done: …)` names the ticket the criterion went to (this
    repository's id or `game#NNNN`), or says `dropped, <why>`.
  - `--pr-branch` warns (not fails) when the PR's done ticket has a
    `(not done:` criterion and its title is the same as on the base
    branch: "a split moved scope out; does the title still say only what
    shipped?".
  - Every done ticket's `- [x] ~~…~~` line becomes `- [ ] ~~…~~`, and
    3438's `- [x] **Split off to 3442:** …` lines become `- [ ] … (not
    done: split off to 3442)`. A line whose `(not done: …)` says CI
    checks it instead of a local run (for example "not done locally …
    CI's `api` job checks it") was done: it becomes `- [x]` without the
    strike, its note kept.
  - The titles (and headings) of the eight done tickets in the table
    above drop what went elsewhere. Then check the other done tickets
    with a `(not done:` line completed since 2026-11-01 the same way,
    and fix those whose title names the dropped part (list them in the
    completion notes).
  - `tickets/README.md` and `tickets/TEMPLATE.md`, where they describe a
    done ticket's criteria, say the new form.
- **(c) A one-token Sonar batch is one PR.** A `policy.jsonc` entry may
  say `"split": false` with a `reason` (a fix of one token or one line
  per finding); `Split-Batch` leaves such a rule's batch whole, however
  many findings. Add the entry for the rule of #648 and #124 (`rust:
  S8863`, as the issues name it; check the key on the issue). The
  `sonar-triage` skill and `tools/sonar-triage/README.md` say so.
  The `sonar-fix` skill: a part's PR body carries `Closes #<part>`
  always; it adds `Closes #<parent>` only when the parent's sub-issues
  list (`gh api repos/{owner}/{repo}/issues/<parent>/sub_issues`) shows
  every other part closed; a parent is never closed while a part is
  open.
- **(d) Cutting the dependency comes first.** The `ask-nick` skill, under
  *What counts as his* or *Format*: when Nick wants an outcome that sits
  behind a parked chain, the first option is cutting the dependency (the
  outcome without the chain, and what it loses), and the second is
  unparking the chain, with its size: the chain's tickets and their
  estimated lines, never "costs nothing". 2602 and 2093 are the example.
- **The working session closes GitHub issue #648** (fixed by #656, which
  had no `Closes`) after checking Sonar reports none of its findings,
  with a comment naming #656; and, if #124's parts are all closed, says
  so on #124.
- Shared skills change (`work-ticket`, `sonar-triage`, `sonar-fix`,
  `ask-nick`): run `pwsh -File scripts/sync-agent-skills.ps1`, then
  `-Check` (`AGENTS.md`, *Shared instructions and skills*).

**Out (do not do):**

- Rewriting the subjects of commits already on `main`: the change feed
  keeps them; the rule stops new ones.
- Making the title check fail: a title can't be read for meaning; the
  warning and the skill are the rule.
- Moving the ticket lint into a crate of its own (3448): this ticket
  changes the lint where it is when the session starts.
- Changing `-MaxFindingsPerIssue` or the split of any other rule.
- The work the split-off tickets took over (2787, 3434, 3442, 3354):
  theirs, unchanged; only the done tickets' titles move.
- 3083 and the parked chain behind it: named as the example only.
- Any rule on which ticket is worked next (Nick picks, 2026-11-28).

**Estimated size:** about 700 lines (code 150, tests 200, docs and
skills 150, the done tickets' edits not counted), doubled from the
steps.

## Implementation steps

1. Read `check_done_boxes`, `check_follow_ups_line` and their tests in
   `crates/xtask/src/tickets.rs` (where the lint lives at the start), and
   how `--pr-branch` reads the base branch's copy of a ticket.
2. Write the lint's tests first: `- [x] ~~a~~ (not done: why)` fails;
   `- [x] **Split off to 3442:** a` fails; `- [ ] ~~a~~ (not done: why)`
   passes in a done ticket; `- [ ] a` fails; for the PR's done ticket,
   `(not done: moved to 3441)` and `(not done: dropped, the API moved)`
   pass and `(not done: later)` fails; the title warning shows when the
   title is the base's and not when it changed.
3. Change the lint and its error text (it names the new form).
4. Convert the done tickets' lines (a script in the scratch folder, LF
   line ends, run once; not committed), then fix the titles and
   headings of the tickets in the table, then the others found.
5. The skills: `work-ticket` (a, b), `sonar-triage` and `sonar-fix` (c),
   `ask-nick` (d); `tickets/README.md`, `tickets/TEMPLATE.md`,
   `tools/sonar-triage/README.md`. Then `pwsh -File
   scripts/sync-agent-skills.ps1` and `-Check`.
6. `sonar-triage.ps1`: read `split` from a policy entry (a `split` without
   a `reason` is an error, as `accept` without one is) and skip
   `Split-Batch` for it; the policy entry; a dry run
   (`./tools/sonar-triage/sonar-triage.ps1`) shows the rule's batch whole.
7. Close #648 as the Scope says.
8. Run the gates.

## Acceptance criteria

- [ ] `work-ticket` says finished, tested code past the split point lands
      with a `Size:` line or moves unchanged to a stacked PR, never
      reverted.
- [ ] `work-ticket` says a done ticket's title and heading drop the
      scope a split moved out, and the PR title follows.
- [ ] The lint's cases of step 2 pass, and each fails when its rule is
      taken out (shown in the completion notes).
- [ ] No done ticket has a `- [x] ~~` line or a `- [x] **Split off`
      line, and `cargo xtask ticket-lint` passes.
- [ ] The eight titles in the table say only what shipped; the notes
      list any other title fixed.
- [ ] A dry run of the Sonar triage shows a `split: false` rule's batch
      as one issue, and the other rules split as before.
- [ ] `sonar-fix` says when a part's PR closes the parent, and how to
      check; #648 is closed with a comment naming #656.
- [ ] `ask-nick` offers cutting the dependency, with the chain's size,
      before unparking a chain.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint's cases of step 2.
- A dry run of `sonar-triage.ps1` with the new policy entry (no test
  harness for the script exists; its output in the completion notes).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
