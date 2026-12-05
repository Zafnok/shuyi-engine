---
id: "3735"
title: "The question pass in the skills: a new ticket is read cold for what it would make a worker ask, a worker settles facts and technical choices before code, and only product questions reach Nick, numbered with a default"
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

# 3735 — The question pass, in the skills

## Context

Nick, in ticket 2925's session (`docs/decisions.md`, 2026-12-03, *which
of others' agent habits the studio's loop takes*): Matt Pocock's
interviewing skills "on a loop". The report,
[`docs/research/2925-skills-as-glue.md`](../../docs/research/2925-skills-as-glue.md)
§4, reads them at `mattpocock/skills` `fe3b143d` (MIT). In our own
words: open questions form a dependency tree; each round asks every
question whose parents are settled, each with a suggested answer; facts
the repository can settle are looked up, never asked; it ends only when
nothing is left open and the owner confirms. There the user calls it by
name, and the source admits a model skips the confirmation, guesses
which questions are ready, and sometimes answers its own questions.

Here nobody calls it. This ticket is the part that needs no new crate:
the skills take the pass at fixed moments, and the ticket lint guards
the rules a model would skip (`AGENTS.md` rule 14: a sentence is not a
guard). 3736 later holds the tree as data in `shuyi-work`.

What exists: `write-ticket` aims for a ticket "a model can finish
without asking" but never tests it; `work-ticket` §0.3 re-checks a
ticket's names against the code; `ask-nick` asks at most three product
questions with options and a recommendation. The studio's word for this
is the *question pass*; no file, section or skill is named after the
source's skills (decision of 2026-12-03).

## Nick input

None. AGENTS.md already settles who decides what: Nick the product, the
agent everything technical.

## Scope

**In:**
- **A ticket's `## Open questions` section**, one line per question
  node, while any is open:
  `- Q<n> [<kind>] (needs Q<a>, Q<b>) <question> | default: <answer> | <state>`.
  - `<kind>` is `fact`, `technical`, `product` or `look`.
  - `<state>` is one of:
    - `open`;
    - `held: <why>`;
    - `settled by doc: <ref>`, where the ref is a path with a line, an
      ADR, a decisions.md heading or a ticket id;
    - `settled by agent: <where it is written>`;
    - `settled by nick: <decisions.md heading>`.
  - A settled question is folded into the ticket's text. The section is
    deleted when every line is settled.
- **The ticket lint** (`crates/xtask/src/tickets/`) checks the section:
  - it appears only in `tickets/open/`;
  - each line parses;
  - a `product` line is never `settled by agent`;
  - a `fact` line settled by doc names a ref;
  - an open `product` line needs `nick_input: decision` on the ticket;
  - a `needs` id exists in the section.
- **`write-ticket`, a new last step: the cold read.** A fresh subagent
  is given only the new ticket and the files it links. It lists every
  question it would have to ask to finish it. Each one is then settled
  in the ticket (facts by lookup, technical choices by the writer) or
  written as an open line in the section.
- **`work-ticket` §0, the question pass**, beside §0.3's stale-name check
  and reusing its lookups. The worker:
  - turns the ticket's doubts and the cold read's lines into the
    section;
  - settles, in this order:
    - facts by lookup (grep, `shuyi docs`, done tickets, the game's
      repository), citing where;
    - questions a standing decision covers (decisions.md, ADRs), cited
      and never asked;
    - technical questions, decided and written in the ticket before any
      code, and in an ADR when `write-adr`'s bar is met;
  - sends product questions to `ask-nick`, the ones that free the most
    lines first;
  - on a `look` question, attaches a picture or clip (the MCP's
    `frame_png`) to the product question instead of describing it.
  A question that only Nick can settle stops the ticket as §1 already
  says; no code is written on a guessed product answer.
- **`ask-nick`'s wording:**
  - each question gets a stable id (`Q<n>`, the section's) and names
    which of the skill's product categories it is;
  - the options are numbered, and the recommendation is the default:
    a one-word reply ("yes") takes every default in the message;
  - its picker stays (the report's row 8: Nick's questions are choices
    between options with costs).
- `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.

**Out (do not do):**
- The tree as data in `shuyi-work`, the planner holding an item whose
  tree is open, journal events, a game's question files, and the pass in
  the conductor's skills: 3736.
- A goal with no tickets becoming tickets: 3737.
- Changing the routing table or the floor (3712, ADR-0187 §5).
- Prototype items for `look` questions, beyond attaching a picture.

**Estimated size:** about 900 lines (code 300, tests 300, skills and
docs 300).

## Implementation steps

1. Parse the `## Open questions` section in the ticket lint's model of a
   ticket; add the checks above with one message each.
2. Unit tests per check: a passing section, then one bad line each.
3. `write-ticket`: the cold read as its last step, with the subagent's
   brief (only the ticket and its links) and how each line is settled.
4. `work-ticket` §0: the pass, merged with §0.3; §1's stop names it.
5. `ask-nick`: ids, categories, numbered options, one word takes the
   defaults.
6. `tickets/README.md`: the section's format. `sync-agent-skills.ps1`.
7. A trial: run the cold read on three open tickets of different blocks
   and record in the completion notes how many questions each raised,
   split by kind, and how many reached Nick.

## Acceptance criteria

- [ ] The ticket lint fails each of:
  - a `product` line `settled by agent`;
  - a `fact` line settled by doc with no ref;
  - an open `product` line on a ticket without `nick_input: decision`;
  - the section in a done ticket;
  - a `needs` id that isn't in the section.
- [ ] A well-formed section with open `fact` and `technical` lines
      passes the lint.
- [ ] `write-ticket` ends with the cold read; `work-ticket` §0 has the
      pass; `ask-nick` numbers its options and takes "yes" for every
      default.
- [ ] `sync-agent-skills.ps1 -Check` passes.
- [ ] The trial's counts are in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each lint check, passing and failing.
- Integration: the ticket lint over a temporary `tickets/` holding one
  good and one bad section.

## Progress

- Steps 1–2: `tickets/questions.rs` parses the section and checks it; unit and run tests pass. Next: step 3, `write-ticket`'s cold read.
- Steps 3–6: `write-ticket`'s cold read, `work-ticket` §0.4, `ask-nick`'s ids and defaults, `tickets/README.md`'s *Open questions*; sync `-Check` passes. Next: step 7, the trial.

## Completion notes
