---
id: "3546"
title: "One set of test and tool helpers in shuyi-cli and xtask: scratch folders, argv, git, cargo metadata and the module catalog's types"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3546 — One set of test and tool helpers in `shuyi-cli` and xtask

## Context

The redundancy sweep of 2026-11-28 found the same small helpers written
again in each module of `crates/cli` and `crates/xtask`. Each verifier
re-counted its lines.

- **Scratch folders.** 25 files define their own
  `fn scratch`/`fn temp_dir`. Most are the same six-line body:
  `temp_dir().join(format!("shuyi-<prefix>-{name}-{pid}"))`, then
  remove, then create. They are listed by
  `grep -rlnE "fn (scratch|temp_dir|tmp_dir)\(" crates`; 23 of them are
  in `crates/cli`. About 180 test lines end with a hand-written
  `let _ = fs::remove_dir_all(…)` that a panic skips. A folder that
  removes itself when dropped already exists, `TempDir` in
  `crates/cli/src/repos/host.rs` (about line 118).
- **argv.** 19 copies of `fn args(&[&str]) -> Vec<String>`
  (`grep -rnE "fn args\(.*&\[&str\]\) -> Vec<String>" crates`).
- **git.** The same `fn git(root, args) -> Result<String, String>` is in
  `crates/xtask/src/docs_rules.rs:321`, `pr_size.rs:397`, `gates.rs:1022`,
  `crates/cli/src/private_assets.rs:70` and `worktrees/trim.rs:677`.
  Variants are in `merges.rs`, `changelog.rs`, `ids.rs`, `paths.rs`,
  `book_pad.rs` and the tickets lint. `base_of` is byte-identical in
  `docs_rules.rs:365` and `pr_size.rs:452`.
- **cargo.** Three identical `cargo locate-project` calls:
  `catalog.rs`, `export/paths.rs` and `notices.rs`. The pipes-and-tail
  block in `mcp/child.rs` and `mcp/forward.rs` is about 20 lines,
  repeated.
- **The module catalog.** `crates/xtask/src/modules.rs:73-160`
  re-declares `Concerns`, `Concern`, `Pick`, `Choice`, `Info` and
  `Answered`, which `shuyi_cli::catalog` owns, and their own docs say so.

The retro of PRs #489–#680 (2026-11-28) found four more sets the sweep
missed (each line checked at `b5f697ce`):

- **Process runners.** Four `Ran` structs, each a process's result
  with different field names, and two `Runner` traits:
  - `crates/xtask/src/api.rs:307` (`Ran { ok, stdout, stderr }`) and
    `:314` (`Runner`: `run(dir, program, &[&str])`, `run_with_env`);
  - `crates/xtask/src/script.rs:191` (`Ran { code: Option<i32>, stdout,
    stderr }`) and `:201` (`Runner`: `run(dir, program, &[String])`,
    `run_with_input`);
  - `crates/cli/src/repos/host.rs:16` (`Ran { ok, stdout, stderr }`, with
    `said()`);
  - `crates/cli/src/contract/lint.rs:147` (`Ran { success, stdout,
    stderr }`, behind its own `Cargo` trait at `:154`).

  About 40 fakes in tests build one of them
  (`grep -rn "impl Runner for\|impl Cargo for\|-> Result<Ran" crates`).
  `crates/cli/src/contract/run.rs:177` has a private `Ran` that is a
  played session, not a process: it is not one of them.
- **Zola front-matter splitters.** Four readers of the `+++` block, which
  disagree on a CRLF file: `crates/xtask/src/book.rs:359` and
  `llms.rs:553` trim the line's end (`\r` passes), while
  `changelog.rs:794` (`strip_front_matter`, `strip_prefix("+++\n")` at
  `:797`) and `crates/cli/src/contract/docs/corpus.rs:119`
  (`split_front`, `strip_prefix("+++\n")` at `:120`) find no front
  matter in a CRLF file and keep it in the text.
- **TOML string escapers.** Three, all in xtask. Only
  `site_data.rs:179` (`quoted`) escapes `\n` and other control
  characters. `changelog.rs:788` and `guides.rs:458` (both
  `toml_string`) escape `"` and `\` alone, so a text with a newline
  would make invalid TOML. Their callers pass one line today
  (`guides::description` joins its lines with spaces; the changelog's
  titles and descriptions are made by `Release`), so no page is wrong
  yet: a latent bug.
- **Ticket-id readers.** `guides.rs:391` (`ticket_ids`, a `BTreeSet`
  from `read_dir`), `site_data.rs:197` (`ticket_ids`, a `HashSet`
  through `tickets::read_ticket_files`) and `api.rs:1466`
  (`done_ticket`, a file found by its `NNNN-` prefix) each read
  `tickets/<folder>/` names their own way.

That is about 600 lines saved, almost all of it test code, and about 150
more from the four sets above.

## Nick input

None.

## Scope

**In:**
- **`shuyi_cli::scratch::Scratch`**, promoted from `repos::host::TempDir`:
  it derefs to `Path`, takes an optional parent, and has `keep()` for a
  test that inspects the folder after a failure. The xtask uses it
  through its `shuyi-cli` dependency.
- **A `#[cfg(test)] pub(crate) mod testing` in `crates/cli`** with
  `scratch(prefix, name)` and `argv(&[&str])`. The variants (aside's
  debug and deps folders, attached's `shuyi.ron`, the ledger's counter)
  keep a wrapper of two or three lines. Do the same in `crates/xtask`.
- **`shuyi_cli::tools::git(dir, args)`**: untrimmed, with an option for
  `GIT_TERMINAL_PROMPT=0`. Add `default_base(root)` and
  `workspace_manifest(root)`, plus `take_pipes_and_tail(child)` for
  `mcp`. Each caller keeps its own error wording and its own trimming.
- **`crates/xtask/src/modules.rs`** reads
  `shuyi_cli::catalog::{Concerns, ModuleInfo}`. `deny_unknown_fields`
  replaces its `KEYS` check.
- **One process runner**, `shuyi_cli::tools::{Ran, Runner}`:
  - `Ran { code: Option<i32>, stdout, stderr }`, with `ok()` (exit 0),
    `said()` (host.rs's: stderr, else stdout, trimmed), and
    `Ran::passed(stdout)` and `Ran::failed(code, stderr)` for the fakes,
    so each fake changes by a line;
  - `Runner` with `run(dir, program, args: &[&str])`, and `run_with_env`
    and `run_with_input` as provided methods that answer "this runner
    can't" (the fakes that need neither write nothing more), and one real
    `System` runner;
  - the four callers use them. `api::Ran` and `api::Runner` stay
    nameable where they are (a `pub use`). `contract::lint`'s `Cargo`,
    `Ran` (`success`, `stdout`, `stderr`) and `ThisMachine` are public
    API, and `lint(&dyn Cargo, …)` and `contract::cli::lint` take a
    `Cargo`, which a game may implement: they keep their names, fields
    and signatures, and only `ThisMachine::run`'s body runs through
    `System` (a `tools::Ran` turned into a `lint::Ran`). No break, so
    no `Breaking:` line.
- **One front-matter splitter**, `shuyi_cli::tools::front_matter(text)
  -> Option<(&str, &str)>` (the TOML and the body), no I/O: it skips a
  BOM, takes `+++` lines with `\n` or `\r\n` ends, and is `None`
  without a closing `+++`. The four callers keep their own errors (book's and
  llms' `shown:line` messages, the changelog's "use the whole text",
  the corpus's "no title").
- **One TOML string escaper** in xtask, `site_data::quoted`'s body (it
  escapes `"`, `\`, `\n` and every control character), used by
  `changelog.rs` and `guides.rs` in place of their `toml_string`.
- **One ticket-id reader** beside `read_ticket_files`
  (`crates/xtask/src/tickets.rs:276`): `ticket_ids(dir)` and
  `ticket_file(dir, id)`. `guides.rs`, `site_data.rs` and `api.rs` use
  them.
- **Behaviour:** none for a game. Only test and tool internals change.

**Out (do not do):**
- **The changed-files listings.** They differ on purpose: pr-size uses
  `numstat -z -M` with untracked files, docs-rules uses `--name-only
  --no-renames`, and the tickets lint leaves untracked files out. Keep
  each one.
- Sharing `argv` across crates: it would need a test-support feature.
- The flag parsers themselves: 3451.
- `contract/run.rs`'s private `Ran` (a played session, not a process).
- Changing what 2028, 2035 and 3415 call: they plan work through
  `api.rs`'s `Runner`, which keeps its name and path (a `pub use`), so
  nothing in them changes.

**Estimated size:** about 1,550 lines changed (about 1,100 removed, 450
added).

**Split:** past 900 lines, split off steps 3–6 (the git, cargo and
catalog helpers, the runners, the front matter, the TOML escaper and
the ticket ids) into a new ticket. Keep the scratch folders and argv
here.

## Implementation steps

1. Move `TempDir` to `crates/cli/src/scratch.rs` as `Scratch`. Keep a
   `pub use` in `repos::host` only if the API job asks for it.
2. Add the `testing` modules. Replace the scratch helpers and the `args`
   copies, and drop the trailing `remove_dir_all` teardowns where the
   guard now lives to the end of the test.
3. Add `crates/cli/src/tools.rs` (git, base, manifest, pipes). Route the
   copies through it, keeping each caller's error text.
4. Point `modules.rs` at the catalog types and delete its own.
5. Add `Ran` and `Runner` to `crates/cli/src/tools.rs`, with
   `Ran::passed` and `Ran::failed`. Move `api.rs`, `script.rs`,
   `repos/host.rs` and `contract/lint.rs` onto them, then their fakes.
6. Add `front_matter` to `tools.rs`, with its tests first (LF, CRLF, a
   BOM, no closing line). Point `book.rs`, `llms.rs`, `changelog.rs` and
   `corpus.rs` at it. Move `quoted` to one `pub(crate)` escaper and
   delete the two `toml_string`s. Add `ticket_ids` and `ticket_file` to
   `tickets.rs` and point the three readers at them.

## Acceptance criteria

- [ ] `grep -rlnE "fn (scratch|temp_dir)\(" crates` finds only the shared
      helpers and the wrappers this ticket keeps.
- [ ] `grep -rnE "^fn git\(" crates` finds one definition.
- [ ] Every cli and xtask test passes, and no test leaves a
      `shuyi-*` folder in the system temp folder after it passes.
- [ ] `cargo xtask check-modules` gives the same result on
      `docs/modules.ron`, and names an unknown key.
- [ ] `grep -rnE "^pub struct Ran\b" crates` finds two definitions,
      `shuyi_cli::tools::Ran` and the public `contract::lint::Ran`.
- [ ] A CRLF page's front matter is read by all four callers: the
      corpus gives its title, and the changelog strips it (tests).
- [ ] A title or description holding a newline is written as TOML that
      the `toml` crate reads back equal, in `changelog.rs` and
      `guides.rs` (tests).
- [ ] `grep -rn "fn ticket_ids\|fn done_ticket" crates/xtask/src` finds
      only `tickets.rs`'s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Scratch` removes its folder on drop and on panic, and `keep()`
  keeps it. `git` with a bad argument returns the error text.
- Unit: `front_matter` on LF, CRLF, a BOM and a missing closing line;
  the escaper on `"`, `\`, a newline and a control character, read back
  by `toml`; `Ran::ok` and `said`; `ticket_ids` skips `README.md`.
- The existing tests are the regression suite.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
