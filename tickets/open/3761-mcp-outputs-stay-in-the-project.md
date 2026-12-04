---
id: "3761"
title: "A file an MCP tool writes stays inside the project, and a tool that replaces a file is marked destructive"
type: bug
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3761 — A file an MCP tool writes stays inside the project, and a tool that replaces a file is marked destructive

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #762 (ticket
3713, `clip` and `compare`).

1. **An output path can leave the project.** Each contract operation
   that writes a file joins the path it is given onto its folder and
   writes there, making folders on the way, with no check:
   - `clip` and `compare`: `root.join(out)`, then `create_dir_all` and
     `fs::write` (`crates/cli/src/contract/clip.rs:385-390`);
   - `bake`: its `out` (`crates/cli/src/contract/bake.rs:512`) and its
     `sheet` (`bake.rs:525`);
   - `sfx`: its `out` and `wav`, from the working folder
     (`crates/cli/src/contract/sfx.rs:152`);
   - `attach`: `--screenshot` (`crates/cli/src/contract/attach.rs:903`)
     and `--perf-follow` (`attach.rs:712`, `File::create`, which empties
     a file that is there);
   - `export`: its `out` folder (`crates/cli/src/export.rs:433`);
   - `playtest`: its `history` folder
     (`crates/cli/src/contract/playtest.rs:320`).

   `Path::join` with an absolute path drops the base, and nothing refuses
   a `..` part, so through the MCP server one tool call (from a prompt a
   page or a file injected, say) can write or empty any file the user
   can: `{"out": "../../.bashrc"}` or `{"out": "C:/Users/…"}`. A grep of
   `crates/cli/src/contract` for a containment check found none.

2. **The annotations say these tools lose nothing.** `Effect::Loses` is
   documented as "files replaced, a running game ended"
   (`crates/cli/src/mcp.rs:709`), but `access()` gives `clip`, `compare`,
   `bake`, `sfx` and `attach` `Access::writes` (`mcp.rs:772-773`, 780,
   784, 793), so their `destructiveHint` is false although each
   replaces a file of the same name without asking. 3471 classed `bake`
   and `sfx` as "writes the project, not destructive". That holds only
   for new files, not for files they replace. An MCP client decides which
   calls to ask the person about from these hints.

**Earlier fix of the class:** none in the contract. 2207 (done) refused
absolute, `..`, backslash and empty parts for a bundle layer's paths
(`check_path` in `crates/assets/src/bundle.rs:329`), and that is the
shape to follow here. No ticket in `tickets/done` checked a contract
operation's output path (searched for "path traversal", "outside the
project", "absolute path").

**Why the MCP server and not the CLI:** a person's shell is theirs, and
CI relies on it. `ci.yml:407` runs `cargo shuyi bake --target desktop
--out ../../target/debug/hello-grid.pack` from `examples/hello-grid`. The
MCP server takes its input from an agent, which may have read something
hostile. So the check sits where the MCP server hands an input to an
operation, and the CLI keeps paths as given.

## Nick input

None.

## Scope

**In:**
- One function, `contract::paths::inside(given: &str) -> Result<(),
  BadOutput>` (a new module `crates/cli/src/contract/paths.rs`), that
  refuses an empty path, an absolute one (`/x`, `\x`, a drive such as
  `C:` or `C:/x`, a UNC `\\host\x`), and any `..` part, splitting on
  both `/` and `\`. Its rules are 2207's `check_path`, with backslashes
  read as separators instead of refused (a Windows agent writes them).
- One table, `output_fields(op: Op) -> &'static [&'static str]`, naming
  each operation's input fields that are output paths: `clip.out`,
  `compare.out`, `bake.out`, `bake.sheet`, `sfx.out`, `sfx.wav`,
  `attach.screenshot`, `attach.perf_follow`, `export.out`,
  `playtest.history`, and any other a grep of the contract for
  `fs::write`, `File::create`, `create_dir_all` and `.join(` on an input
  field finds. The MCP host (`crates/cli/src/mcp/host.rs`) checks each
  field present in a call's input against `inside` before it runs the
  operation, and answers `SH`-coded `WRONG_ARGUMENTS` naming the field
  and the path. No file is written.
- `access()` (`crates/cli/src/mcp.rs`): every tool that may replace a
  file that is already there is `Access::loses`: `clip`, `compare`,
  `bake`, `sfx` (with `out` or `wav`), `attach` (with `screenshot` or
  `perf_follow`). Each row's comment says what it replaces.
  `idempotent` stays as it is. `export` is already `loses`.
- `docs/contract.md`: one paragraph under the MCP server's section
  saying output paths through MCP are relative and stay inside the
  folder, and which tools are destructive and why.
- A `Behaviour:` line in the completion notes: through MCP, an absolute
  or `..` output path is refused, and five tools' `destructiveHint` is
  now true.

**Out (do not do):**
- The CLI: `cargo shuyi … --out <anything>` keeps working as now
  (`ci.yml:407` relies on it).
- Symbolic links inside the project that point out of it: the project's
  own links are the project's choice.
- Input paths that are only read (`import`, `replay`'s record,
  `crash`'s report): reading leaks nothing an agent couldn't read with
  its own tools, and a separate ticket can follow if one is wanted.
- Refusing to replace an existing file: the tools replace their own
  outputs by design; the annotation says so instead.

## Implementation steps

1. Write `crates/cli/src/contract/paths.rs` with `inside` and
   `BadOutput` (an enum: `Empty`, `Absolute`, `Parent`; `Display` names
   the problem). Unit-test it as below.
2. Write `output_fields(op)` beside `access()` in `crates/cli/src/mcp.rs`
   and a test that every `Op` whose input schema has a field named in it
   exists (a misspelt field fails).
3. Grep the contract for every writer (`fs::write`, `File::create`,
   `OpenOptions`, `create_dir_all`, `fs::copy`, `fs::rename`) and add any
   input field it writes through to the table. Add a test, the class
   guard, that walks `crates/cli/src/contract/**.rs` and
   `crates/cli/src/export.rs` for those calls and fails on a file that
   writes but whose `Op` has no row in `output_fields` and isn't on a short
   list of operations that write only fixed paths (`new`, `add`), each
   with its reason.
4. In `mcp/host.rs`, before dispatch, read each listed field of the
   call's JSON input (a string, or absent) and refuse a bad one.
5. Change the five rows of `access()` to `loses`, and update the
   annotation tests in `crates/cli/src/mcp/tests.rs` and
   `crates/cli/tests/it/mcp.rs`.
6. `docs/contract.md`; gates.

## Acceptance criteria

- [ ] Through the MCP server, `clip` with `out` `../x.gif`, `/tmp/x.gif`,
      `C:/x.gif` or `\\host\x.gif` answers `WRONG_ARGUMENTS` naming
      `out`, and no file is written (checked in a temporary folder whose
      parent is watched).
- [ ] The same for `bake.out`, `bake.sheet`, `sfx.out`, `sfx.wav`,
      `attach.screenshot`, `attach.perf_follow`, `export.out` and
      `playtest.history`: one test each.
- [ ] `out` `clips/a.gif` and `clips\a.gif` still write inside the
      project.
- [ ] The CLI's `cargo shuyi bake --out ../x.pack` still writes (a test
      of the CLI path).
- [ ] `tools/list` gives `destructiveHint: true` for `clip`, `compare`,
      `bake`, `sfx` and `attach`.
- [ ] Guard: the test of step 3 fails when a contract file writes a file
      for an `Op` with no row in `output_fields` (shown by a test of the
      walker on a fixture text).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`contract/paths.rs`): empty, `.`, `a/../b`, `..`, `/a`, `\a`,
  `C:`, `C:/a`, `c:\a`, `\\h\a` refused; `a`, `a/b.gif`, `a\b.gif`,
  `a.b/c` accepted.
- Integration (`crates/cli/tests/it/mcp.rs`): each listed field refused
  over the server, no file written; one accepted path written inside.
- Unit (`mcp/tests.rs`): the annotations of the five tools.
- The class guard of step 3 and its fixture test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
