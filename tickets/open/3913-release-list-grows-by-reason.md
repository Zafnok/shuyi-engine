---
id: "3913"
title: "Only Nick's decision or a split of a listed ticket adds to 2005's `blocked_by`: each open blocker carries a `release:` reason the ticket lint checks"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 3913 — Only Nick's decision or a split of a listed ticket adds to 2005's `blocked_by`

## Context

The retro of PRs #720–#830 (2026-12-04) found that the first release's
list grows faster than it drains, and mostly by agents' choices.
Between `6c9d3233` (the previous retro, #686) and `0839c3e5` (#830):

- 2005's `blocked_by` grew from **92 to 110** ids. Its open blockers
  went from **16 to 19**, although 15 PRs closed blockers. Each
  commit's diff of the list (`git log 6c9d3233..0839c3e5 --
  tickets/open/2005-the-first-release-on-crates-io.md`, then the
  `blocked_by` lines of each commit compared with its parent's):
  - #780 (3525, Nick's decision of 2026-12-01, *what 1.0 is for*):
    2139, 2231, 2359 and 3282;
  - #793 (2099's lint): 3563, 3567, 3568, 3583 and 3723;
  - #770 (3582): 3591, its follow-up;
  - #800 (2139): 2170, split off 2139 (`(not done: moved to 2170)`,
    `tickets/done/2139-parked-fixed-point-numbers-vectors-rects-and-an-arena.md:301`);
  - #804 (3518): 3284, a break it found
    (`tickets/done/3518-an-outside-module-tries-the-extension-api.md:304`);
  - #817 (3556): 3901, 3902, 3903 and 3904, its split;
  - #818: 3813, a game request Nick OK'd in chat;
  - #822 (3282): 3289, work its scope left out
    (`tickets/done/3282-draw-order-sort-keys-on-the-frames-items.md:182`).
- About 8 of the 18 trace to Nick's decisions: 2139, 2170, 2231, 2359
  and 3282 (12-01); 3567 and 3568 (named for the MVP on 11-28); 3813.
  The other ~10 were choices made by the session at hand: a follow-up
  filed as `MVP`, or a ticket the lint found outside the list.
- **2099's lint steers toward adding.** Its error for an open `MVP`
  ticket the list doesn't name says "add it to 2005's `blocked_by`, or
  give it the milestone it really has"
  (`crates/xtask/src/tickets/release.rs:74`). #793's lint found six
  such tickets: it added five to the list and moved one (3585) to
  `After MVP` (`tickets/done/2099-release-blockers-linted-and-listed.md:236`). Nothing
  asks why a ticket joins.
- **Nick's rules point the other way.** On 2026-12-01 he asked to
  "stay hyperfocused on shipping *something* to crates.io soon"
  (`docs/decisions.md:3080`), and ruled "Nothing joins the first
  release only to spare a later break" (`docs/decisions.md:3113`).
  On 2026-11-28 he said the backlog may grow (`docs/decisions.md:2990`):
  this ticket doesn't cap the backlog, only what the release waits for.
- **A decision's text was amended by a work PR.** #817 (3556, commit
  `2189c5a9`) added "then 3904 for its last two" inside Nick's 11-28
  decision (`docs/decisions.md:2988`; `git log -S'then 3904' --
  docs/decisions.md`). A lint that reads "a decision names the id"
  would take that line as Nick's.

So the release's list needs a reason per ticket, checked: either a
decision of Nick's that names it, or a split of a ticket already on the
list. Anything else is a question for Nick, or a milestone after the
release.

**How the rule reads this retro's own additions.** The ticket-only PR
that files this ticket adds 3905, 3906, 2172, 3761, 3907, 2877, 2173
and 3580 to 2005's `blocked_by`: Nick picked the retro's first tier on
2026-12-04. Under this ticket each of them reads `release: decision
2026-12-04`. That passes only if `docs/decisions.md` has a
`## 2026-12-04: …` section that names each of the eight, written by the
same commit as its heading (step 5). If that PR records no such
section, the lint refuses all eight, and this ticket's PR records
Nick's answer first (*Nick input*). None of the eight is a split.

**How it reads the 19 open blockers today** (checked by hand on
`0839c3e5`; the PR runs the lint and trusts it over this list):

- a decision that names it: 2035, 2786, 2847, 3511 and 3512 (11-28),
  and 2843 and 2359 (12-01). 3563 is named in the 11-28 tiers
  decision, but only as the ticket that writes the tiers; the lint
  can't tell the difference, so the PR reads that section and asks
  Nick if it doesn't say 3563 joins the release;
- a split: 3901, 3902 and 3903 (of 3556:
  `tickets/done/3556-every-growable-type-moved-before-release.md:326`),
  3904 (the same paragraph, and not the 11-28 line #817 wrote), and
  3723 (of 3467: `(not done: moved to 3723`,
  `tickets/done/3467-session-answers-only-whats-new.md:168`);
- neither: 3284, 3289 and 3591 (follow-ups, not splits), 3583 and 3560
  (from the retro of 11-28, named in no decision), and 3529 (Nick's
  legal decision, which 2847 waits for, named in no decision either).
  These six are asked (*Nick input*).

Related: 2099 (done) wrote the lint this extends. 3556's split is the
model of a legitimate split: its **Split** line said where, and its
notes name the four tickets.

## Nick input

**Decision:** once the lint exists, for each open ticket that 2005
waits for and that has neither a decision nor a split as its reason (six
today: 3284, 3289, 3529, 3560, 3583, 3591, plus 3563 if the 11-28
section doesn't put it in the release; recount when the PR runs),
does it stay in the first release? Ask once, as one batched question
with the `ask-nick` skill. Give each ticket's one-line *what* and
size, and say why it joined (whose PR, and what it found). Recommend
keeping a ticket that fixes a gate or a break a game would feel. Record
the answer in `docs/decisions.md` as one dated section that names each
ticket that stays. A ticket he drops gets the milestone `After MVP`,
leaves 2005's `blocked_by`, and loses its `release:` line.

## Scope

**In:**
- A new optional frontmatter field, `release:`, on any open ticket. It
  is **required** on every open ticket that 2005's `blocked_by` names.
  Two forms:
  - `release: decision YYYY-MM-DD`: a `## YYYY-MM-DD: …` section of
    `docs/decisions.md` names the ticket's id as a word, and that line
    was written by Nick's decision (step 5);
  - `release: split of NNNN`: NNNN is in 2005's `blocked_by` (open or
    done), and NNNN's ticket names this id in a paragraph or list item
    that also says `split` or `moved to`.
- New ticket-lint errors (`crates/xtask/src/tickets/release.rs`), each
  naming the file and the fix:
  - an open ticket 2005 waits for with no `release:`;
  - a `release:` in neither form;
  - a decision date with no section that names the id;
  - a split whose NNNN is off the list, or doesn't name the id that way;
  - a `release:` on an open ticket 2005 doesn't name (stale).
- 2099's first error, reworded so that changing the milestone comes
  first: "{path}: an open `MVP` ticket that 2005's `blocked_by` doesn't
  name: give it the milestone it really has (most tickets: `After
  MVP`); only a decision of Nick's or a split of a ticket 2005 names
  adds it to 2005's `blocked_by`, with its `release:` reason". The
  second error (a blocker's blocker of another milestone) gets the same
  order.
- The `release:` lines written on every open blocker, by the readings
  in the Context, rechecked when the PR runs. Then the six without a
  reason are settled by Nick's answer.
- Docs (the `document` skill): `tickets/README.md`'s frontmatter block
  gains the field; the `write-ticket` skill's *An `MVP` ticket goes in
  2005's `blocked_by`* says how a ticket joins. The `work-ticket` skill's
  split (§5) says a split's tickets carry `release: split of NNNN`.
  The two skills don't grow: each paragraph is rewritten in place, and
  3513 is about to cap them.

**Out (do not do):**
- Ranking tracks or deciding what sessions pick before the release:
  Nick's 2026-11-28 rule (*Nick picks the tickets*), and 3559's question.
- Capping the backlog, or the number of tickets in the release.
- Whether 3901–3904 stay in the release (ADR-0195 against the 12-01
  rule): they pass as splits here. That question is Nick's, asked from
  the retro, not by this lint.
- Giving decisions ids (3516): the reason names a date.
- Capping the skills' bytes (3513): this ticket only keeps the two
  skills from growing.
- The roadmap's *Left before the release* block and its done marks.
- Done tickets: a `release:` line on one is never read.

**Estimated size:** about 1,200 lines (code 500, tests 550, docs 150),
counted from the steps and doubled. The `release:` lines are ticket
data, which `cargo xtask pr-size` leaves out.

**Split:** past 1,000 lines, split off step 5 (the blame check of a
decision's line) into a new ticket. This PR then accepts any section of
that date that names the id, and the Context's #817 case stays open
until the new ticket lands.

## Implementation steps

1. **The field.** `crates/xtask/src/tickets.rs`: `TicketFields` gains
   `release: Option<String>` (`scalar_string(map, "release")`), with a
   doc comment naming this ticket.
2. **The reason.** In `crates/xtask/src/tickets/release.rs`:
   `enum Reason { Decision(String), Split(String) }` and
   `parse_reason(&str) -> Result<Reason, String>`. Accept exactly
   `decision YYYY-MM-DD` (a real date) and `split of NNNN` (four digits).
   Anything else is the "neither form" error, which quotes both forms.
3. **The decisions index.** `decision_sections(text) -> Vec<Section>`:
   for each `## YYYY-MM-DD: …` heading of `docs/decisions.md`, its date,
   its heading's line, and its lines up to the next `## `. CRLF is read
   as LF. A line names an id when the id is a whole word in it: use the
   lint's four-digit test (`tickets.rs:954`) on the line's words, not a
   new one.
4. **The split check.** `names_split(text, id) -> bool`: the
   paragraphs and list items of a ticket's file (split at blank lines and
   at `- ` items) where `id` is a whole word and either `split` or
   `moved to` appears. Read NNNN's file from `open/` or `done/`.
5. **The decision's line is Nick's.** For a decision reason, run `git
   blame --porcelain docs/decisions.md` once per lint run, through the
   lint's `git` helper (`crates/xtask/src/tickets.rs:1419`). A line that names the id
   passes when its commit is the one that wrote the section's heading,
   or when the commit's summary is `[NNNN] …` and ticket NNNN has
   `nick_input: decision` or `type: decision` (a PR of the `ask-nick`
   skill). Otherwise the error says: "{path}: `release: decision
   {date}`: the line of docs/decisions.md:{line} that names {id} was
   written by {commit summary}, not by Nick's decision; ask Nick (the
   `ask-nick` skill) or name a split". Without git (a tarball), warn
   and skip this step: the CI `tickets` job has full history
   (`fetch-depth: 0`).
6. **The errors**: `check_reasons(tickets, decisions, blame) ->
   Vec<String>`, called from `check` beside `check_blockers`. The five
   errors are listed under *Scope*. Reword 2099's two messages as the
   Scope says, and update the tests that match their text.
7. **The data.** Write `release:` on every open ticket in 2005's
   `blocked_by`, as the lint reports. For the ones with no reason, ask
   Nick (*Nick input*) and apply his answer: a decision section naming
   the ones that stay, and for the ones dropped, `After MVP`, out of
   2005's list, then `cargo xtask roadmap`.
8. **Docs**, as in the Scope: `tickets/README.md`'s frontmatter block
   (one line and two sentences), the `write-ticket` paragraph rewritten,
   and the `work-ticket` §5 sentence on a split.

## Acceptance criteria

- [ ] An open ticket in 2005's `blocked_by` with no `release:` fails the
      lint, naming the file and both forms.
- [ ] `release: decision 2026-12-01` passes on a ticket the 12-01
      section names, and fails on one it doesn't, naming the date.
- [ ] `release: split of 3556` passes on 3901 (3556's notes name it in
      the paragraph that says "split"), and fails on 3289 written as
      `split of 3282` (3282 names 3289 only as a follow-up).
- [ ] A split of a ticket that isn't in 2005's `blocked_by` fails.
- [ ] A decision line written by a commit that isn't the section's own
      and isn't a decision ticket's PR fails, naming the line and the
      commit (the #817 case: 3904 as `decision 2026-11-28`).
- [ ] A `release:` on an open ticket 2005 doesn't name fails as stale.
- [ ] 2099's error for an open `MVP` ticket outside the list offers
      the milestone first, then the two reasons.
- [ ] Every open ticket in 2005's `blocked_by` has a `release:` line
      that passes, or was dropped from the list by Nick's recorded
      answer.
- [ ] `tickets/README.md` and the two skills describe the field. The
      `write-ticket` and `work-ticket` skills are no larger in bytes
      than before this PR.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (the repository's own process).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`release.rs`): `parse_reason` on both forms, a bad date, a
  three-digit id and free text; `decision_sections` on two sections of
  one date, CRLF, and a heading with no body; `names_split` on a split
  paragraph, a `moved to` criterion, a follow-up line (fails), and an id
  that is only part of a word (fails).
- Unit (`check_reasons`): each of the five errors from a small set of
  fake tickets, with a fake blame (its line, its commit and its
  summary) and no real git; a passing set gives no error.
- Integration: the lint passes on the repository after step 7.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
