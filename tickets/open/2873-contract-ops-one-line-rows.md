---
id: "2873"
title: "contract.md's operations table is an index of one-line rows, and each operation's flags, answers and refusals move to a section of its own"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2873 — contract.md's operations table is an index of one-line rows

## Context

An outside review of the repository (2026-11-28, by a Claude session
that read the code, docs and history and built nothing) found the
contract's reference too dense for the readers it is written for:
"contract.md packs whole specs into single table cells; the export row
alone runs to hundreds of words." Agents are this repository's main
readers, and a table row is one line. An agent that wants one flag of
one operation has to read the whole row, and often the whole table, to
find it.

Measured on `origin/main` at `049b8cf6` (2026-11-28):

- `docs/contract.md` is 994 lines and about 14,100 words. *The
  operations* (lines 12–106) is a table of 25 rows holding about 4,900
  words, about a third of the document.
- The longest cells, by words: `export <target>` (line 30) 1,068;
  `playtest` (26) 436; `bake` (29) 310; `export --release --recipient`
  (32) 290; `run` (22) 267; `new` (16) 266; `crash` (34) 202; `check
  --target` (18) 195. Thirteen more cells pass 100 words.
- `crates/cli/tests/it/docs.rs`,
  `every_operation_has_its_row_in_the_operations_table` (about line 82),
  reads the table: every name in `Op::ALL` has a row starting `` | ` ``,
  and every row names an op (or `schema`).
- `crates/cli/src/contract/flags.rs` says "`docs/contract.md` points
  here": an op's flags are the ones its `usage` text names, and the
  module's test drives each op's parser with each one.

The fix is a shape, not new facts. The table becomes an index an agent
reads in one go, and each row's detail moves to a section an agent
reaches by its heading, or by `shuyi docs`, which finds a section more
easily than a cell.

**Either order with 3427:** if 3427 is done, keep what it settled for
`schema` (a row of *The operations*, or listed with the CLI-only
commands) and its four tests passing; if not, nothing to do (3427 edits
the table in its new shape, and its tests read the session tables, not
this one).

## Nick input

None.

## Scope

**In:**
- *The operations* in `docs/contract.md`: one row per op, three
  columns as today (`Op`, `Does`, `Needs`). The `Op` cell is the bare
  name in backticks (`` `export` ``), the `Does` cell one sentence of at
  most 30 words that ends with a link to the op's section, and `Needs`
  as today.
- A new `## Each operation` section after *The operations*, with one
  `### \`<op>\`` heading per op, in the table's order. Each holds what
  its row held, in this order: the usage line in a code block; one
  paragraph on what it does; its flags as a list, one flag per item;
  what it answers; and its refusals, one problem code per item.
- The three `export` rows (lines 30–32) become one `### \`export\``
  section with three subsections (packaging, `--plan`, `--recipient`).
- `every_operation_has_its_row_in_the_operations_table`: also checks
  each row's `Does` cell is at most 30 words and each op in `Op::ALL`
  has its `### ` heading under `## Each operation`.
- A test in `flags.rs`'s tests, which already reach `usage`: every
  flag an op's usage names appears in backticks in that op's section.
- Links into the table from other docs, the skill pack and the book
  keep resolving (`check-links`). A link that pointed at the table for
  one op points at that op's section.

**Out (do not do):**
- Changing any operation, flag, answer or problem code. This is a
  move: a fact the old row held is in the new section, in other words
  only where a sentence has to be split.
- The rest of contract.md (*The answer*, *Perf traces*, *The MCP
  server* and after).
- Table cells in other documents (3558).
- The book's chapter 10 and the MCP server's descriptions (3427).

**Estimated size:** about 1,100 lines (docs 950, tests 150).

**Split:** past 1,300 lines, split off the `export` section (the three
`export` rows, about 1,500 words) into a new ticket. The 30-word test
names those three rows as left for it until that ticket lands.

## Implementation steps

1. Read `docs/contract.md` lines 1–106, `tests/it/docs.rs`'s
   `section` and `first_name` helpers, and `flags.rs`'s `usage` and its
   test.
2. Write both tests first and see them fail on today's contract.md.
3. Save today's table rows to a scratch file. For each row, write its
   `###` section, then cut its cell to one sentence and a link.
4. Check no fact was lost: for each op, every backticked term of its old
   row (flags, codes, file names, field names) appears in its new
   section. Do it with a short script over the scratch file, and put
   the script and its empty output in the completion notes.
5. Fix the links `check-links` reports.
6. Run the gates.

## Acceptance criteria

- [ ] *The operations* has one row per op in `Op::ALL` (and `schema`
      as 3427 leaves it), each `Does` cell at most 30 words and ending
      with a link to its op's section.
- [ ] `## Each operation` has a `### ` section for every op, in the
      table's order, with usage, flags as a list and refusals as a list.
- [ ] The two tests exist and pass, and each fails when a row grows
      past 30 words, a section is missing or a flag is left out of its
      section (shown in the completion notes).
- [ ] The backticked-term check of step 4 prints nothing for every op.
- [ ] contract.md's word count after is within 5% of before (both
      numbers in the completion notes): the shape changed, not the
      length.
- [ ] `cargo xtask check-links` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the table test's 30-word cap and its section check; the
  flags-in-section test.
- Snapshot / integration: none; `check-links` covers the anchors.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
