---
id: "3586"
title: A Sonar batch's issue body stays under GitHub's limit, and one batch that fails to sync doesn't stop the others
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3586 — A Sonar batch's issue body stays under GitHub's limit

## Context

Found in the review of 3554 (#730). `tools/sonar-triage/sonar-triage.ps1`
writes one table row per finding in an issue's body (`Format-IssueBody`,
about lines 492–545), with no bound. GitHub refuses a body over 65,536
characters. Until 3554, `-MaxFindingsPerIssue` (25) kept every body
small. A `policy.jsonc` entry with `"split": false` (3554) now keeps a
rule's batch whole, however many findings: a batch of about 150 findings
with long messages passes the limit.

`Invoke-Gh` throws on a nonzero exit, and `Sync-GitHubIssue` doesn't catch
it. So one refused body stops the whole `-Apply`, and the batches after
it, the sub-issue links and the closing of stale issues don't run.

## Nick input

None.

## Scope

**In:**

- `Format-IssueBody` stays under GitHub's limit, with a margin. Past it,
  the table lists as many rows as fit and then one line: how many more
  findings there are, and names each one left out: its file and line,
  one short line each. A link alone can't do it: a part of a file cut by
  line shares its file and rules with its siblings, so any filter lists
  theirs too. If even those lines don't fit, the body names the first
  and last left out (file and line) and how many lie between, and adds a
  SonarCloud link that lists the batch's findings at least: the rule's
  for a rule batch, one filtered by files and rules (`files=` and
  `rules=` on `/project/issues`) for a file or long-tail batch, and the
  hotspot list (`/project/security_hotspots`, filtered by file) for
  security hotspots, whose `securityhotspot:<category>` keys are the
  script's labels, not SonarCloud rules. Each link is checked against
  SonarCloud before it is used.
- `Sync-GitHubIssue`: a batch whose create or edit fails is reported, by
  key and error, and the run goes on with the others. The run then exits
  nonzero, so the weekly workflow shows the failure.
- `tools/sonar-triage/README.md` says both.

**Out (do not do):**

- Changing `-MaxFindingsPerIssue`, or which rules are kept whole.

**Estimated size:** about 200 lines (script 120, docs 30, a dry run in
the notes in place of tests: the script has no test harness).

## Implementation steps

1. Measure the body as it is built, and stop the table at a bound below
   65,536 characters, naming the rest.
2. Catch the failure of one batch's sync, collect it, and exit nonzero at
   the end.
3. A dry run with `-MaxFindingsPerIssue 1000` and a policy that keeps
   every rule whole, and a body cut short (a test value of the bound), in
   the completion notes.

## Acceptance criteria

- [ ] No issue body the script writes is over 65,536 characters,
      whatever the batch's size; a cut table names how many findings it
      leaves out and links them.
- [ ] A part's left-out findings can be told from its own body, apart
      from its siblings' (a dry run on a file cut by line).
- [ ] A cut hotspot batch links SonarCloud's hotspot list, not
      `/project/issues`.
- [ ] A batch whose sync fails is reported, the others sync, and the run
      exits nonzero.
- [ ] `tools/sonar-triage/README.md` says both.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- A dry run with a bound small enough to cut a body (in the completion
  notes; no test harness for the script exists).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
