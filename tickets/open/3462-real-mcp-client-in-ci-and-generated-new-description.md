---
id: "3462"
title: "A real MCP client checks the server in CI, and the `new` tool's description is generated from the templates and the input"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3462 — A real MCP client checks the server in CI, and the `new` tool's description is generated

## Context

The retro of PRs #489–#680 (2026-11-28) found two gaps in the MCP
server's checks. Both are of one kind: what a client sees is written or
tested by us alone.

**(a) Only our own client speaks to the server.** 3435 (done) gave the
server protocol 2026-07-28 (`STATELESS`, `crates/cli/src/mcp/server.rs:75`),
3436 (done) ran the long tools as tasks, and 3440 (done) ran forwarded
calls as tasks. Every test of it is a client we wrote:

- `crates/cli/src/mcp/server/tests/tasks.rs` drives `Server::handle`
  with a fake `Forward`, in process;
- `crates/cli/tests/it/mcp.rs` (`Client`, line 36) spawns `shuyi mcp`
  and writes JSON-RPC by hand, on the older protocols (it never names
  2026-07-28 or `tasks/get`).

Neither PR checked a client that someone else wrote. 3436's acceptance
criterion (its line 160) and 3440's (lines 104–113) read
`[x] ~~Checked by hand in Claude Code …~~ (not done …)`: each session
drove the server over stdio with messages it wrote itself. If we
misread the spec, our tests and our server agree on the same mistake,
and the first client to notice is a person's.

**(b) The `new` tool's description is kept by hand.** `const NEW` in
`crates/cli/src/mcp.rs` (lines 437–446) names the template's short names
(`grid`, `blank`) and `NewInput`'s fields (`name`, `id`, `storage`,
`engine`, `private_url`, `force`, …) as literal text. The short names
live in `templates/shuyi-default/template.ron` (`short_names`, line 41),
and `new::usage` already reads them from `template::built_in()` through
`short_names` (`crates/cli/src/contract/new.rs:394`, called at line 683).
`NewInput` is `crates/cli/src/contract/new.rs:97`. The test of the
description (`crates/cli/src/mcp/tests.rs:151-153`) checks two
substrings, "from the session's folder" and "`questions`". A new short
name or a new field leaves the description wrong, and nothing fails.

The wizard's command line has two more hand-kept lists, in
`crates/cli/src/contract/new/questions.rs`: `TAKES_A_VALUE` (line 44,
`new`'s options that take a value, so `parse` passes the value on
unread) and the flags `parse` matches for `Flags` (line 60; the arms at
lines 93–118). 3429 (done) checks every flag the usage names against the
op's input (`crates/cli/src/contract/flags.rs`: `CLI_ONLY` at line 22,
`RENAMED` at line 87). But it reads the usage text, not these lists: a
value flag added to `parse_args` and the usage but not to
`TAKES_A_VALUE` makes `new --name --github` read `--github` as a name,
and the test still passes.

## Nick input

None.

## Scope

**In:**

- **(a) The client.** A folder `tools/mcp-check/`, made as
  `tools/web-check/` is: `requirements.in`, a hash-pinned
  `requirements.txt` from `pip-compile --generate-hashes`, and
  `check.py`. It uses an official MCP SDK's client (the Python SDK,
  `mcp` on PyPI, unless step 1 finds it can't), over stdio, against the
  built `shuyi mcp` in `examples/hello-grid`. It:
  - initializes on **2025-11-25**, lists the tools, and checks that
    `start`, `step`, `scene` and `new` are among them, each with an
    `inputSchema`;
  - calls `start` (with `project`), then `step`, then `scene`, and
    checks each result has `structuredContent` with no `error`;
  - on **2026-07-28**, if the pinned SDK speaks it: declares the tasks
    extension, calls `start` as a task, polls `tasks/get` until the task
    is `completed`, then calls `step`; and answers the server's
    `input_required` `roots/list` request (3435's `ROOTS`) through the
    SDK's own roots handler;
  - prints each call and its result's status, and exits 1 on the first
    failure, naming the call.
- **A CI job `mcp-client`** in `.github/workflows/ci.yml`, run when
  `needs.changes.outputs.code == 'true'`, as `web-render` sets up Python
  (a venv, `pip install --require-hashes -r …`). It builds `shuyi` once
  (`cargo build -p shuyi-cli --bin shuyi`), runs `check.py`, and is
  added to `ci-result`'s `needs`. A Dependabot `pip` entry for
  `/tools/mcp-check`, as `/tools/web-check` has.
- **Licences (ADR-0002 §8).** Nothing in `tools/mcp-check` ships in a
  game, but each package in `requirements.txt` is under one of §8's code
  licences, and none is denied. Read each package's licence from its
  PyPI metadata (`pip show`, or the `License` and classifiers) and list
  them in the completion notes. The Python SDK is MIT. If a package is
  denied or unknown, use another SDK release or the TypeScript SDK, and
  say why.
- **A test fails first.** The PR shows the job failing on a broken
  server: a local run with `tasks/get` answering a wrong status (or any
  one-line break the client catches), in the completion notes.
- **(b) The description, generated.** `NEW` becomes the fixed text
  around two generated lists: the short names from
  `template::built_in()`'s `short_names` (through `new::short_names`, so
  `usage` and the tool say the same), and the optional fields from
  `NewInput`'s schema (the `new` tool's `inputSchema` `properties`, less
  the ones the prose already explains: `dir`, `template`, `answers`,
  `set`, `questions`). `description` returns `&'static str` today: keep
  that with a `LazyLock<String>`, or change it to return `Cow<'static,
  str>`, whichever is smaller. The short names' glosses ("a title and a
  turn-based grid stage…") go, since `template.ron` keeps them only as
  comments; `questions: true` lists what each answer does.
- **The description's test** (`crates/cli/src/mcp/tests.rs`, beside the
  one at line 151): every short name of the built-in template and every
  property of `NewInput`'s schema appears in the description, in
  backticks. It fails on today's `NEW` if a property is taken out of
  the text (shown in the completion notes).
- **The wizard's flags under 3429's test** (`crates/cli/src/contract/flags.rs`):
  - every flag the `new` usage shows with a value (`--name NAME`) is in
    `TAKES_A_VALUE`, is one `questions::parse` reads a value for
    (`--owner`, `--visibility`, `--assets-visibility`, `--private`,
    `--private-folder`), or is a concern's flag
    (`wizard::concern_flag`), and every entry of `TAKES_A_VALUE` is shown
    with a value;
  - every flag `questions::parse` matches is in the usage and in
    `CLI_ONLY` or `RENAMED`. To read `parse`'s flags, give `questions.rs`
    a `const FLAGS: &[(&str, bool)]` (the flag, whether it takes a
    value) that `parse` matches through, and `TAKES_A_VALUE` stays for
    `parse_args`' own;
  - each GitHub question's flag (the last argument of the question
    builders, `github_question` at line 217 to
    `assets_visibility_question` at line 298: `"--github"`, `"--visibility"`,
    `"--private"`, `"--assets-visibility"` and the folders' question's)
    is one of `FLAGS`.
- **Behaviour for a game:** none. The `new` tool's description changes
  wording; no type, flag or answer changes. No break.

**Out (do not do):**

- Taking out the by-hand checks of 3434 and 3437: Claude Code's own
  interface is what they check, and this client is not it.
- A lint that refuses a struck acceptance criterion: another ticket of
  this retro.
- 3427's test that each description names its input's required
  properties: the generated `new` text names every property, so it
  passes whichever lands first, and 3427 needs no change.
- Other tools' descriptions (3427's).
- Running the client on Windows or macOS: stdio is the same; one Linux
  job.

**Either order with 3434:** if 3434 is done, `check.py` also asks
`resources/list` on 2025-11-25 and reads one `skill://` resource it
lists; and, if the pinned SDK speaks 2026-07-28, asks `resources/list`
there (a Learn page listed) and `skills/list` if it speaks the skills
extension, reading one `skill://` URI `skills/list` names. The
2026-07-28 calls the pinned SDK can't make go to step 1's follow-up
ticket, which lists them. If not, nothing to do (3434 adds those calls
to `check.py`).

**Either order with 3437:** if 3437 is done and the pinned SDK speaks
2026-07-28, `check.py` also declares `elicitation` there, calls `new`
with a scratch `dir`, accepts the first form with its defaults through
the SDK's elicitation handler, and checks that the game is made; if the
SDK doesn't speak it, that call goes to step 1's follow-up ticket. If
not, nothing to do (3437 adds that call to `check.py`).

**Estimated size:** about 900 lines (code 400, tests 350, docs 150),
`requirements.txt` not counted.

**Split:** past 900 lines, split off part (b) (the description and the
wizard's flags) into a new ticket.

## Implementation steps

1. **Pick the client.** Read the Python SDK's release notes (and the
   TypeScript SDK's, `@modelcontextprotocol/sdk`): the newest release
   that speaks 2025-11-25 over stdio, and whether it speaks 2026-07-28
   and its tasks. Pin that one. If no release speaks 2026-07-28, the
   job checks 2025-11-25 alone, the completion notes say so, and you
   write a follow-up ticket (`write-ticket`) for the 2026-07-28 calls,
   blocked by nothing, which says to try the SDK's newer release.
   No issue or PR on the SDK (`AGENTS.md`, rule 12).
2. Write `tools/mcp-check/check.py` and its requirements; run it
   locally against `cargo run -p shuyi-cli -- mcp` in
   `examples/hello-grid` (under WSL or Linux if the Windows venv is
   awkward). Break the server on purpose once and see it fail.
3. Add the `mcp-client` job, the `ci-result` need and the Dependabot
   entry.
4. Generate `NEW`; write its test.
5. Add `FLAGS` to `questions.rs` and the three checks to `flags.rs`'s
   tests; see each fail once on a flag removed from a list.
6. Docs: `docs/contract.md`'s *The MCP server* says a real client checks
   it in CI (one sentence, the job's name); `docs/README.md`'s row for
   CI's checks, if one lists the jobs.

## Acceptance criteria

- [ ] The `mcp-client` job runs on a code PR, passes on this branch,
      and is in `ci-result`'s `needs`.
- [ ] `check.py` lists the tools and calls `start`, `step` and `scene`
      on 2025-11-25 through an official SDK's client, pinned by hash.
- [ ] On 2026-07-28, `start` runs as a task that `check.py` polls to
      `completed`, then `step` answers; or the completion notes say no
      pinned SDK release speaks 2026-07-28 and name the follow-up
      ticket.
- [ ] A broken server fails the job, naming the call (completion notes).
- [ ] Every package in `tools/mcp-check/requirements.txt` has one of
      ADR-0002 §8's code licences, listed in the completion notes.
- [ ] The `new` tool's description names every short name of the
      built-in template and every property of `NewInput`'s schema, and
      no short name or field is a literal in `crates/cli/src/mcp.rs`.
- [ ] A value flag of `new`'s usage left out of `TAKES_A_VALUE` and
      `FLAGS` fails a test, and so does a flag of `FLAGS` the usage
      doesn't show (each tried once; completion notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- CI: the `mcp-client` job.
- Unit: the description's names and fields; the flags' three checks.
- Manual: the job failing on a broken server, once.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
