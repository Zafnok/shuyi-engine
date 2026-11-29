---
id: "3471"
title: "The MCP tool list says each tool's access (read-only, destructive, idempotent), stays under a size budget with compact answer schemas, and can be cut to groups"
type: feature
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3471 — Tool annotations, a size budget and tool groups

## Context

Nick put this ticket in the MVP on 2026-11-28 (`docs/decisions.md`,
*the analysis of other engines*): an agent pays for every call's size,
so the first strangers' agents get the cheap answers. 2005 waits for it.
The outside review's 2873 (contract.md's operations as one-line rows)
and 3427 (the MCP docs in step with the tools) are about the docs of the
same tools; this ticket is about what the tools send.

`tools/list` (`mcp::tools`, `tool_listing` in `crates/cli/src/mcp.rs`)
lists 26 tools, each with its full input and output JSON Schema and a
description. The schema files those come from add up to about 325 KB
(`crates/cli/schemas/`, pretty-printed; `session.step.output.json` and
`run.output.json` are about 27 KB each), and a client puts the list in
the model's context. No tool says whether it only reads.

- **Unreal MCP** answers `tools/list` with four meta-tools
  (`list_toolsets`, `describe_toolsets`, `describe_tools`, `call_tool`),
  and maps its `AIAccessMode` Read, Write or Execute to MCP's
  `readOnlyHint`, so the client knows when to ask the user.
- **Defold** sorts tools into privilege tiers. **hybridindie's Godot
  server** turns on only its inspection set by default; **NPGameDev's**
  `discover_tools` turns groups on; **Unity-MCP** hides tools until
  shown.

MCP's tool `annotations` (`readOnlyHint`, `destructiveHint`,
`idempotentHint`, `openWorldHint`, and `title`) are in both protocol
generations the server speaks (ADR-0156).

## Nick input

None.

## Scope

**In:**
- **Annotations** on every tool, from one table in `mcp.rs`
  (`fn access(op: Op, session: bool) -> Access`), with a test that every
  `Op` has a row:
  - read-only: `check`, `lint`, `modules`, `run`, `replay`, `crash`,
    `import` (without writing), `doctor`, `explain`, `docs`, `attach`
    (it presses a player's keys, so `readOnlyHint: false`,
    `destructiveHint: false`), the session's `scene`, `frame_png`
    (it plays idle frames with `every`: not read-only then; say so in
    `description`), `events`, `perf`;
  - writes the project, not destructive: `new` (refuses a folder that
    isn't empty without `force`), `add` (idempotent: `changed: false`
    the second time), `bake`, `sfx` (with `out`/`wav`);
  - destructive: `autobalance` (`--apply` writes the stage's files),
    `export` (replaces its `--out` folder), the session's `reset` and
    `start` (the running game is lost);
  - `openWorldHint: false` on all (nothing goes over the network; `new`
    never makes a repository through MCP, contract.md).
  A `title` for each (`Play the session's game on`).
- **A size budget:** a test fails when the compact JSON of `tools/list`
  (the old protocol's answer) is over a budget kept in
  `crates/cli/src/mcp.rs` as a constant, set in this PR to the measured
  size after the change below, rounded up to the next 4 KB, and written
  in the completion notes with the before and after. The budget only
  goes down, as `tools/line-budget.ron` does.
- **Compact answer schemas:** `outputSchema` keeps its structure
  (`type`, `properties`, `required`, `$defs`, `enum`, `items`,
  `anyOf`) and drops `description` and `title` below its top level, so a
  client still validates `structuredContent`. The descriptions stay in
  the checked-in schemas and are served by `shuyi schema <name>` and, on
  2026-07-28, as a resource `shuyi://schema/<name>` beside 3434's.
  **Either order with 3434:** if 3434 is done, add the schemas to its
  `resources/list` and `resources/read`; if not, `shuyi schema` alone
  serves them, and 3434 adds the resource (its clause says so).
- **Tool groups:** `shuyi mcp --tools <groups>` (and `SHUYI_MCP_TOOLS`)
  lists only the groups named, comma-separated: `play` (the session's
  tools and `attach`), `look` (`docs`, `explain`, `modules`, `check`,
  `lint`), `make` (`new`, `add`, `import`, `sfx`, `bake`), `test`
  (`run`, `replay`, `crash`, `playtest`, `autobalance`), `ship`
  (`export`, `doctor`); `all` by default, so nothing changes for a
  client that doesn't ask. A tool not listed is refused with `-32602`
  naming its group. `shuyi mcp install --tools <groups>` writes the flag
  into the entry. A forwarded server gets the same flag.
- Docs: `docs/contract.md` (*The MCP server*: annotations, groups, the
  budget), the book's *Tools for agents*, `shuyi mcp --help`.

**Out (do not do):**
- Meta-tools (`list_toolsets`, `call_tool`) in place of the tools: the
  groups and the budget come first; write a ticket if the measured list
  stays too large for a client.
- Changing any tool's input or answer.

**Estimated size:** about 700 lines (code 300, tests 250, docs 150).

## Implementation steps

1. Read `crates/cli/src/mcp.rs` (`tools`, `tool_listing`,
   `output_schema`, `description`), `mcp/server.rs` (`tools/list` on
   both protocols, forwarding), `mcp/install.rs`, ADR-0156 and the MCP
   spec's tool annotations.
2. Measure today's compact `tools/list` and write it down.
3. Add the access table and the annotations, with the test.
4. Compact the output schemas; add the resource or the `schema` note.
5. Add the groups, the flag, the variable and `install --tools`.
6. Set the budget; docs. Gates.

## Acceptance criteria

- [ ] Every tool in `tools/list` has `annotations` with all four hints
      and a `title`; `reset` and `export` have `destructiveHint: true`;
      `docs` has `readOnlyHint: true`.
- [ ] The compact `tools/list` is under the budget, and the completion
      notes give its size before and after.
- [ ] A `step` answer still validates against the listed `outputSchema`
      (the scripted client test validates `structuredContent`).
- [ ] `shuyi mcp --tools play,look` lists only those groups' tools; a
      call of `export` is refused naming `ship`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the access table covers `Op::ALL` and `Op::SESSION`; compacting
  keeps every `required` and `$ref`.
- Integration: the budget test; the groups in `crates/cli/tests/it/mcp.rs`.

## Completion notes
