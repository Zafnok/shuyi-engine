---
id: "3751"
title: "A ticket that waits on the user starts with the first wave, prepares its question, hears the course while it waits, and holds only what needs its answer"
type: feature
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3730", "3732"]
nick_input: none
completed:
---

# 3751 — A ticket that waits on the user

## Context

Nick, 2026-12-03 (`docs/decisions.md`, *a ticket that waits on the user
blocks only what needs its answer*): he sets a course ("do feature
ABCD") and goes to sleep. Of its eight tickets, 1 and 3 have no
blocker and 2 needs his direction; 4 waits on 1 and 3, 5 on 2 and 4, 6
on 5, 7 on 4 and 8 on 7. He wants 1, 2 and 3 to start at once, each in
its own session; 2 to wait on him while 4, 7 and 8 run and land; 5 and 6
to wait for 2; and 2 to hear what the other sessions did while it
waits.

What the open tickets already give, and what they lack:

- The planner (ADR-0187 §2, 3701) holds an item only while a hard edge
  is unmet or a blocking question holds it, and sorts the ready ones by
  rank and critical-path length. In Nick's graph it already runs 4, 7
  and 8 while 2 waits, and holds 5 and 6.
- 3732 reads `nick_input` as `Item::human` and holds a `Decision` or
  `Setup` item *before its work starts*, asking the user when it
  becomes ready. Nothing prepares the question while the user is away,
  so the course's slowest edge, the user's answer, starts last among
  its peers, and the user wakes to a question no one has researched.
- 3730 addresses a run's messages by the resources it shares, so ticket
  1's landing reaches ticket 2 only if their footprints meet. Nothing
  tells a waiting item what landed on its course, and a question asked
  at midnight is stale by morning: its options' costs, and even which
  options exist, can change when 4 lands.
- In Claude Code a question asked with a blocking tool
  (`AskUserQuestion`) holds the turn that asked it until the user
  answers (checked 2026-12-03; check it again on the day). Asked in the
  conductor's chat, it stops the whole loop while the user sleeps.

**Either order with 3712:** if 3712 is done, extend its `shuyi work
answer` to take `--item <id>` for an engine ticket's waiting question,
writing the `answered` event below; if not, add `shuyi work answer
<item> --text <text>|--option <n> --ack R<n>` for a waiting item, and
3712 extends it to a game's question files.

**Either order with 3736:** if 3736 is done, an item held `unready` by
an asked `Product` node is a waiting item here too, and the `answered`
event is its event, gaining `item` and `revision`; if not, add the
`answered` event as below, and 3736 extends it to its question nodes.

**Either order with 3731:** if 3731 is done, a wake (below) is its
push, the one-line pointer through the harness's messaging; if not,
the `conduct` skill sends that pointer itself, and 3731 moves it into
its push.

## Nick input

None. Nick set the behaviour on 2026-12-03; how it is built is
technical.

## Scope

**In:**
- **Two phases of a human item**, in `shuyi-work` (pure, golden
  tables). A `Decision` or `Setup` item (3732's `Human`) whose hard
  edges are met and which has no `waiting` event (below) is *ready to
  prepare*, and `plan` runs it like any ready item. Being prepared is
  that event, not being posted, so a prepared question that hands-off
  keeps unposted is never prepared again. Among ready items of one
  rank it goes first: the user's answer is the slowest edge of a
  course, so its clock starts first. Once its question is posted, it is
  held with 3732's code `human` and takes no slot. Once answered, it is
  ready again, and runs to landing like any item. A `SignOff` item
  keeps 3732's order (worked, then held before landing); while held it
  is a waiting item for everything below.
- **Only what needs the answer waits.** An item whose hard edges reach
  a waiting item is held with `blocked by <id> (waits for the user)`;
  every other item is planned as if the waiting one weren't there. The
  answer is never assumed: the edge stays hard, and no item that needs
  it runs speculatively on the recommendation (ADR-0187 §5's
  provisional decisions are a game's `AskBatched` questions, not this).
  Nick's graph is a golden case: wave by wave, 1, 2 and 3 start; 2
  waits; 4, then 7, then 8 run; 5 and 6 stay held until the answer.
- **The preparation**, in the `work-ticket` skill: a `decision`
  ticket's worker does what `ask-nick` does before it asks (reads,
  finds the options, their costs, a recommendation, "or describe your
  own", at most three questions); a `setup` ticket's worker writes the
  checklist 3732 hands the user. It does nothing that depends on the
  answer. It writes its `## Progress` (3573), then posts.
- **Hands-off** (3732): a human item is still prepared, but only in a
  slot no other ready item wants. Its `waiting` event is written with
  `posted: false`, and the item is held with 3732's code `hands-off`,
  taking no slot, so the loop can end and report it. Turning the mode
  back to attended posts each such question (a `posted` event), which
  is when 3732 asks it.
- **Posting, never blocking the loop.** `shuyi work wait <item>
  --question <file> --ack R<n>` writes a `waiting { item, question: ref,
  revision: 1, posted }` journal event, `posted` true unless the mode is
  hands-off. Every waiting item, posted or not, is listed at the top of
  `status` (3705) with the items its answer frees, the critical path's
  share first ("frees 5, 6; 2 of the course's 3 remaining steps"), an
  unposted one marked as held by hands-off. Only a posted question is
  put to the user:
  - in the waiting session's own pane, as the closing message of its
    turn, never a blocking tool, so the session can be woken (below);
  - through the harness's notification where it has one (checked on the
    day; `harnesses.ron`, 3708, gains the row).
  An unposted one reaches neither until its `posted` event.
  The conductor uses a blocking question tool only when nothing runs
  and nothing is ready. An answer given anywhere (the waiting session,
  the conductor's chat, `shuyi work answer`) is one `answered { item,
  revision, answer: ref }` event; the conductor's next step reads it
  and plans what it frees.
- **The waiting session is idle, not gone.** Where the harness keeps a
  session open between turns (Claude Code's local sessions), it stays
  open and idle, holding no slot of `cap` or `sessions` (3733); where
  it doesn't, a fresh worker resumes it from its progress note (3708).
- **The course's news reaches it.** 3730's addressing gains the course
  (3732): the landing event of an item on the course (3704) reaches every
  live run on it, as one line each (the item, its title, its PR, the
  resources it changed), and so does a `choice` or `agree` on a resource
  the waiting item's footprint names. Reading costs no turn: the lines
  wait in its inbox.
- **A wake brings its question up to date.** A waiting session is woken
  for one turn when an unread line touches its question: a landing of
  an item on its own edge path (a blocker or a dependent), one that
  shares a resource or a lift word with it (3567), or a `choice` on a
  resource its question names. The turn re-reads the question against
  what landed and either leaves it (an `ack` with a one-line why) or
  revises it: `shuyi work wait <item> --revise --question <file> --why
  <text>` writes a `revised { item, revision, why }` event, keeping the
  question's id. It changes no code and no other item. When nothing is
  ready and nothing runs, each waiting item with unread lines gets one
  such turn, so every question the user wakes to reflects all that
  landed. A wake takes a slot like any worker, after every ready item,
  so the cap holds.
- **An answer to an older revision is kept.** The resumed worker reads
  the revisions' whys and its inbox first, and asks again only when
  the option chosen no longer exists or changed in substance, saying
  which revision changed it.
- **An ADR amending ADR-0187** §2 (the two phases, their order, the
  `waits for the user` reason, the course's addressing) and §5 (posting
  instead of asking in the conductor's turn; the wake), and 3732's ADR
  where it says a human item is held before its work starts.
- The `conduct` and `shuyi-conduct` skills: the first wave, posting,
  the wake, reading an answer; the `work-ticket` skill's preparation
  step; `sync-agent-skills.ps1 -Check`.
- A recorded run on the engine, in the completion notes: a course of at
  least six tickets, one a `decision` answered after at least four of
  the others landed; the items landed while it waited, its revisions
  and their whys, and the wall-clock time from its posting to its
  answer.

**Out (do not do):**
- The course, `Human`, hands-off mode and the sign-off's patch identity:
  3732.
- Messages between runs that share resources, and their guard: 3730.
- Delivering a run's messages through hooks: 3731.
- A game's routing by level and provisional decisions: 3712.
- The question pass and an item's question tree: 3735, 3736.

**Estimated size:** about 1,200 lines (code 500, tests 450, skills, the
ADR and docs 250).

**Split:** past 1,000 lines, split off the wake and the revisions (the
`--revise` flag, the `revised` event, the idle refresh) into a new
ticket.

## Implementation steps

1. In `crates/work`: the prepare and waiting phases of a `Human` item,
   their order among ready items and the `waits for the user` reason;
   golden cases, Nick's graph among them.
2. In `crates/cli/src/work/`: `wait` (with `--revise`), the `waiting`,
   `posted`, `revised` and `answered` events (3703's schema, a new minor
   version), and `answer` as the clauses above say.
3. 3730's addressing: the course's landings, and `choice`/`agree` on a
   waiting item's footprint; the wake rule, pure, with unit tests.
4. `status`'s waiting block, with what each answer frees.
5. The skills, `harnesses.ron`'s notification row, the ADR, the docs.
6. The recorded run.

## Acceptance criteria

- [ ] On Nick's graph, `plan` runs 1, 2 and 3 in the first wave with a
      cap of 3; after 2 posts and 1 and 3 land, it runs 4, then 7,
      then 8, and holds 5 and 6 with `waits for the user` until 2's
      `answered` event.
- [ ] A `decision` item ready to prepare runs before a non-human item
      of the same rank.
- [ ] Hands-off: a prepared, unposted item is held with `hands-off` and
      never prepared again, and the loop ends with it listed; neither
      its session's pane nor a notification shows its question; turning
      attended posts it without preparing it again.
- [ ] A posted item takes no slot: with a cap of 2 and one item
      waiting, two other items run.
- [ ] No item whose hard edges reach a waiting item runs, speculative
      or not, before its answer.
- [ ] A landing on the course reaches a waiting item's inbox when the
      two share no resource; a run off the course gets nothing.
- [ ] A landing on a waiting item's edge path wakes it; a landing
      sharing nothing with its question doesn't.
- [ ] `wait --revise` keeps the question's id and adds a revision with
      its why; `status` shows the latest revision.
- [ ] With nothing ready and nothing running, each waiting item with
      unread lines gets exactly one refresh turn.
- [ ] An answer to revision 1 after a revision 2 that removed its
      option is asked again, naming revision 2.
- [ ] In the recorded run the conductor's chat used no blocking
      question tool while anything was ready or running.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two phases and their order in `plan`; the wake rule; the
  course's addressing; the four events' schema.
- Snapshot / integration: Nick's graph as a golden plan, wave by wave;
  `wait`, `wait --revise` and `answer` in a temporary repository of
  tickets.

## Completion notes
