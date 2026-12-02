---
name: write-adr
description: Record a technical/architecture decision as an ADR in docs/adr/. Use when a ticket introduces a new pattern, file format, widely-used dependency, crate, public API shape, or changes/supersedes an existing ADR.
---

# Write an ADR

1. **Next number:** `cargo xtask next-id adr`, from the branch that will
   open the PR. It prints one past the highest that `origin/main`, this
   checkout, every open PR and every reservation hold (ticket 2052), and
   reserves it for this branch's PR as the ref `refs/shuyi/ids/adr/NNNN`
   on `origin`, so no other session takes it (ticket 3564). The ticket
   lint fails a PR that adds an ADR whose number is neither on its base
   nor reserved for it, naming the fix: `cargo xtask next-id reserve adr
   NNNN`. If it warns that `gh` couldn't list the open PRs, check them by
   hand before taking it. `cargo xtask check-docs` still fails two ADRs
   with one number on the merge ref.
2. Copy `docs/adr/0000-template.md` to `docs/adr/NNNN-kebab-title.md`.
   The file name is a few words, not the whole title: `cargo xtask
   check-paths` fails a path over 150 characters, as a game's Windows
   checkout by Cargo adds about 80 and libgit2 stops at 260 (ticket 2071).
3. Fill in four sections:
   - **Context**: the facts and forces, with sources;
   - **Decision**: concrete enough to follow without guessing, naming
     crates, types and files;
   - **Consequences**: good and bad;
   - **Alternatives considered**: each with why it lost.
4. **Don't touch the index** (`docs/adr/README.md`): the adr-index bot
   adds the row on `main` after the merge, from the file's heading (after
   `ADR-NNNN: `) and its `Status:` line, so write those as the row should
   read. `cargo xtask check-docs` fails a PR that edits the table (ticket
   3565, ADR-0182). Until the merge, the new ADR has no row; that is
   expected.
5. **Superseding:** never rewrite an accepted ADR's decision. Write the new
   ADR, then change only the old one's `Status:` line to `Superseded by
   ADR-NNNN`; the bot rewrites its row.
   **Extending, narrowing or amending** works the same way: the new ADR
   says so in its own `Extends:` (or `Amends:`) line, and the old one's
   `Status:` line names it ("extended by ADR-NNNN (§N: what)", "§N
   narrowed by ADR-NNNN", "amended by ADR-NNNN"); no row is edited by
   hand. Why: ADR-0081 extends and narrows ADR-0008 §6, and ADR-0008's
   status didn't say so, so a reader of ADR-0008 alone gated every
   `supported` profile.
6. Include the ADR in the same PR as the ticket that needed it.
7. Refer to the game's ADRs as "game ADR-NNNN" (ADR-0001).

**Product decisions are not ADRs.** These are Nick's and go in
`docs/decisions.md` through the `ask-nick` skill:

- the name;
- the license;
- going public;
- contributions;
- what is parked;
- what the game gets.
