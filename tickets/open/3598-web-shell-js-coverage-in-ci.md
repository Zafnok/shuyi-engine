---
id: "3598"
title: "CI measures the web shell's JS coverage, with tests of net.js, for SonarCloud"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3598 — CI measures the web shell's JS coverage, with tests of net.js, for SonarCloud

## Context

SonarCloud's quality gate wants 80% coverage on a PR's new code
(ADR-0017). The coverage it reads is Rust's alone: CI's `coverage` job
writes `lcov.info` with `cargo llvm-cov`, and `sonar-project.properties`
names only `sonar.rust.lcov.reportPaths`. The web shell's own JS
(`crates/cli/web/*.js`: `net.js`, `sound.js`, `storage.js`,
`gamepad.js`, `languages.js`, `pack-file.js`, `page-files.js`,
`player-files.js`) is in `sonar.sources`, with no coverage report, so
Sonar counts every new line of it as uncovered.

A PR whose other new code is well covered hides this. A PR whose other new
code is in `crates/app` shows it, because Sonar excludes that crate.
PR #824 (ticket 1142) added 73 lines to `net.js`, and its new Rust was
almost all in `crates/app`. Its gate read 27.7% coverage on new code: the
28 new lines of `crates/cli/src/web.rs`, all covered, against `net.js`'s
73, none counted. 1142 checked `net.js`'s queue cap, close codes and
query by hand in the browser pane (its completion notes); nothing in CI
runs that JS against a test.

CI already runs the shell in headless Chromium: `tools/web-check/check.py`
(ticket 2019) with Playwright for Python, in the `web-render` job.
Playwright's Python API has no `page.coverage`. Chromium's DevTools
protocol does, through a CDP session (`context.new_cdp_session(page)`,
then `Profiler.enable`, `Profiler.startPreciseCoverage` with
`callCount` and `detailed`, and `Profiler.takePreciseCoverage`). Sonar
reads JS coverage from `sonar.javascript.lcov.reportPaths`.

Excluding the shell's JS from the gate (`sonar.coverage.exclusions`) would
pass such a PR without measuring anything. That weakens a gate, so it is
not this ticket's answer (`AGENTS.md`, rule 6).

## Nick input

None.

## Scope

**In:**
- **A JS test page** for the shell's plugins, `tools/web-check/js-tests/`:
  an `index.html` that loads each plugin under test with stubs for what
  it calls (`miniquad_add_plugin`, `wasm_memory`, a fake `WebSocket`,
  `window.location`), runs its cases, and reports each pass or failure
  to the console (`js-test: ok <name>` / `js-test: FAIL <name>: <why>`).
  Plain JS in the page, with no npm and no test framework. First,
  `net.js`'s cases:
  - text and binary messages, in order, with their kinds (`shuyi_net_next_kind`);
  - the one 64 MiB cap over both kinds, each message costing 64 bytes
    beside its own: 40 MiB of text and 23 MiB of binary stay open, and 40
    and 24 close the socket. Read the plugin's own record of it,
    `shuyi_net_close_code` 1009 and `shuyi_net_close_reason`'s text: the
    socket's `close()` itself is called with no code (a page may not
    send 1009);
  - many empty messages reach the cap by their cost alone;
  - the close codes: -1 while open, 0 for a close before the open, else
    the event's code and reason (`shuyi_net_close_reason`);
  - `shuyi_net_send_bytes` copies its bytes, and refuses while the socket
    isn't open;
  - `shuyi_net_buffered`, and the hash and query hand-offs.
- **`check.py js-tests <dir>`**: serves that page beside the shell's
  files, opens it, fails on any `FAIL`, a page error or no final
  `js-test: done`, and writes the plugins' coverage as lcov
  (`target/web-check/js-coverage.lcov`): precise coverage over CDP,
  turned from V8's ranges into per-line hits for each
  `crates/cli/web/*.js` the page loaded, with each line's path as Sonar
  reads it (from the repository's root). V8's `startOffset` and
  `endOffset` count the script's source in UTF-16 code units, not UTF-8
  bytes: lines are found in the text as JS indexes it.
- **`check.py boot` writes coverage too** when given `--coverage <file>`,
  so the shell's plugins as a real web build runs them count. The runs
  merge into one lcov file.
- **CI:** the `web-render` job (or the job that runs `check.py`) runs
  `js-tests` and hands the lcov file to the SonarCloud scan as an
  artifact. `sonar-project.properties` adds
  `sonar.javascript.lcov.reportPaths`. The vendored files
  (`mq_js_bundle.js`, `sapp_jsutils.js`) are not ours to test; leave them
  out with `sonar.coverage.exclusions`, beside a comment naming their
  `SHELL_NOTICES` rows.
- Docs: `crates/cli/web/README.md`'s *Checked in CI*, and the run-gates
  skill's *Coverage and SonarCloud*, say how JS coverage is measured and
  how to run `check.py js-tests` by hand.

**Out (do not do):**
- npm, Node, Jest or any JS toolchain for this work: Playwright's
  Chromium is already in CI. The Node steps CI already has
  (`node site/tests/ron-paint.mjs` in `ci.yml`, `node
  tools/sound-parity/ring_test.js` in `sound-parity.yml`) stay as they
  are.
- Tests of the other plugins beyond loading them: each gets cases when a
  ticket changes it (the README says so).
- Any change to the gate's threshold or a coverage exclusion of our own
  JS.
- `crates/app`'s exclusion from Sonar (ADR-0017).

**Estimated size:** about 1,000 lines (code 450, tests 400, docs 150).

**Split:** past 900 lines, split off `boot --coverage` and its merge into a
new ticket, and land `js-tests` with `net.js`'s cases first.

## Implementation steps

1. Read `tools/web-check/check.py`, its `fixtures` mode, CI's
   `web-render` job in `.github/workflows/ci.yml`, the `coverage` job and
   `sonar-project.properties`.
2. Write `tools/web-check/js-tests/index.html` and its `net.js` cases.
3. Add `js-tests` to `check.py`: the server, the console reading, and the
   CDP coverage turned into lcov.
4. Add `--coverage` to `boot`, and merge the lcov files.
5. Wire CI: run `js-tests`, pass the lcov file to the Sonar scan, and
   add `sonar.javascript.lcov.reportPaths` and the vendored files'
   coverage exclusion.
6. Write the docs.

## Acceptance criteria

- [ ] `check.py js-tests` passes on `main`'s shell, and fails, naming the
      case, when `net.js`'s `enqueue` drops the cap check (tried by hand,
      noted in the completion notes).
- [ ] A PR's SonarCloud analysis shows coverage for `crates/cli/web/net.js`
      (its measure link in the completion notes), and `net.js`'s lines
      the cases run count as covered.
- [ ] `mq_js_bundle.js` and `sapp_jsutils.js` are out of the coverage
      measure, and no file of ours is.
- [ ] The JS coverage work adds no npm package, Node step or JS
      toolchain; the Node steps CI already has are unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The JS cases of `net.js` listed under **In**, run by `check.py js-tests`
  in CI.
- Unit (Python's `unittest`, `tools/web-check/test_check.py`, run by the
  same CI job): V8 ranges to line hits, on a small script with a branch
  taken and one not, and on one with a non-ASCII character (`é`, and an
  astral one, two UTF-16 units) before a covered function, so a byte
  count would put the hits on the wrong lines.

## Completion notes

## Progress

- Steps 2–3, 5, 6: the page, `js-tests`, `js_coverage.py` and its tests, CI, Sonar and the docs written; `js-tests` passes locally and fails naming the cap cases without the check. Next: `boot --coverage` on Hello, Grid's web build, then the gates.
