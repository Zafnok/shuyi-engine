//! `cargo xtask game-green <commit> [--repo <owner>/<name>]`: whether a
//! commit may be released (ticket 3551, decision of 2026-11-28).
//!
//! A release waits for two greens on the exact commit it tags:
//!
//! - **the game's report**: Visions of Shuyi, pinned to that commit,
//!   passed its CI on its `main` and set the commit status
//!   [`GAME_CONTEXT`] to `success` here (game#1426);
//! - **this repository's own CI**: the newest push run of `ci.yml` on
//!   that commit concluded `success`. `main` has no required checks day
//!   to day, so only a release needs a green `main`.
//!
//! Both are read with `gh api`, GET only: `gh` must be signed in (`gh
//! auth login`, or `GH_TOKEN` in a workflow), and the reads need no
//! scope beyond reading a public repository.
//!
//! The game's report is trusted as far as who can set a commit status
//! here: only an account or token with write access to this repository
//! can, and the game's is the only one set up to (game#1426's token).
//! Its `target_url`, the game's run, is printed for a person to open.
//!
//! The reading of the answers is apart from the
//! calls ([`read_statuses`], [`read_runs`]), so the tests feed them
//! fixtures.

use serde::Deserialize;

/// The commit status the game sets on the engine commit it pins, when its
/// CI on its `main` is done: `success` when green, `failure` otherwise. The
/// game sets it, not this repository: its `engine-status` job in its
/// `ci.yml`, written by game#1426
/// (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/done/1426-the-engine-hears-when-the-game-is-green-at-its-pin.md`).
/// Renaming it here without the game is a release that never passes.
pub const GAME_CONTEXT: &str = "visions-of-shuyi";

/// The repository read when `--repo` isn't given.
pub const DEFAULT_REPO: &str = "ibasho-corp/shuyi-engine";

/// This repository's CI workflow, by its path: a run's name can change, its
/// file is what `ci.yml`'s jobs are.
const CI_WORKFLOW: &str = ".github/workflows/ci.yml";

/// The command's arguments.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    /// A commit, a tag or a branch, resolved to its commit first.
    pub reference: String,
    /// `<owner>/<name>`.
    pub repo: String,
}

impl Options {
    /// `<commit> [--repo <owner>/<name>]`, in either order; `None` on
    /// anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut reference = None;
        let mut repo = None;
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--repo" if repo.is_none() => repo = Some(args.next()?.clone()),
                flag if flag.starts_with("--") => return None,
                _ if reference.is_none() => reference = Some(arg.clone()),
                _ => return None,
            }
        }
        let repo = repo.unwrap_or_else(|| DEFAULT_REPO.to_owned());
        let (owner, name) = repo.split_once('/')?;
        if owner.is_empty() || name.is_empty() || name.contains('/') {
            return None;
        }
        Some(Self {
            reference: reference?,
            repo,
        })
    }
}

/// One commit status, as `repos/<repo>/commits/<sha>/statuses` lists it.
#[derive(Deserialize)]
struct Status {
    context: String,
    state: String,
    created_at: String,
    target_url: Option<String>,
}

/// One workflow run, as `repos/<repo>/actions/runs` lists it.
#[derive(Deserialize)]
struct Run {
    id: u64,
    path: String,
    status: String,
    conclusion: Option<String>,
    created_at: String,
    html_url: String,
}

#[derive(Deserialize)]
struct Runs {
    workflow_runs: Vec<Run>,
}

/// The newest item by its `created_at` (RFC 3339 in UTC, so the text
/// orders as the time), the first listed on a tie: GitHub lists newest
/// first, and this doesn't lean on it.
fn newest<'a, T>(items: impl Iterator<Item = &'a T>, at: impl Fn(&T) -> &str) -> Option<&'a T>
where
    T: 'a,
{
    items.fold(None, |best, item| match best {
        Some(kept) if at(kept) >= at(item) => Some(kept),
        _ => Some(item),
    })
}

/// How much of an answer `gh` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    /// One object (a commit).
    One,
    /// Every page of a list, as `gh api --paginate --slurp` gives them: a
    /// JSON array of the pages. A list read one page at a time misses what
    /// is past the first hundred (a game status under a hundred newer ones
    /// of other contexts), so every list read here takes this.
    AllPages,
}

/// The game's verdict from the commit's statuses (`json`, every page of
/// GitHub's list, [`Read::AllPages`]):
/// `Ok` with the line to print when the newest [`GAME_CONTEXT`] status is
/// `success`, `Err` naming why not.
///
/// # Errors
///
/// No such status, a newest one that isn't `success`, or JSON that isn't
/// pages of statuses.
pub fn read_statuses(json: &str, commit: &str) -> Result<String, String> {
    let pages: Vec<Vec<Status>> = serde_json::from_str(json)
        .map_err(|e| format!("the game: the statuses of {commit} don't read: {e}"))?;
    let Some(status) = newest(
        pages.iter().flatten().filter(|s| s.context == GAME_CONTEXT),
        |s| &s.created_at,
    ) else {
        return Err(format!(
            "the game: the game hasn't reported on this commit ({commit}, no `{GAME_CONTEXT}` \
             status): move its pin here and let its CI pass"
        ));
    };
    let run = status.target_url.as_deref().unwrap_or("no run named");
    if status.state == "success" {
        Ok(format!(
            "the game: green at {commit}, reported {} ({run})",
            status.created_at
        ))
    } else {
        Err(format!(
            "the game: its newest report on {commit} is `{}`, of {} ({run}): fix the game's \
             CI at this pin, or release a commit it is green on",
            status.state, status.created_at
        ))
    }
}

/// This repository's verdict from the commit's push runs (`json`, every
/// page of GitHub's answer, [`Read::AllPages`]): `Ok` with the line to print when the newest
/// run of [`CI_WORKFLOW`] concluded `success`, `Err` naming the run and
/// what to do.
///
/// # Errors
///
/// No CI run, one still running, one that concluded anything but
/// `success`, or JSON that isn't pages of runs.
pub fn read_runs(json: &str, commit: &str, repo: &str) -> Result<String, String> {
    let pages: Vec<Runs> = serde_json::from_str(json)
        .map_err(|e| format!("our CI: the runs of {commit} don't read: {e}"))?;
    let Some(run) = newest(
        pages
            .iter()
            .flat_map(|page| &page.workflow_runs)
            .filter(|r| is_ci(&r.path)),
        |r| &r.created_at,
    ) else {
        return Err(format!(
            "our CI: no push run of CI on {commit}: it was never pushed to main, and a \
             release is cut from a commit that was"
        ));
    };
    let url = &run.html_url;
    let rerun = format!("gh run rerun {} --repo {repo}", run.id);
    if run.status != "completed" {
        return Err(format!(
            "our CI: its run on {commit} is still `{}` ({url}): wait for it, then run this again",
            run.status
        ));
    }
    match run.conclusion.as_deref() {
        Some("success") => Ok(format!(
            "our CI: green at {commit}, run of {} ({url})",
            run.created_at
        )),
        Some(conclusion) => Err(format!(
            "our CI: its newest run on {commit} concluded `{conclusion}` ({url}): run it \
             again with `{rerun}`, and run this once it passes"
        )),
        None => Err(format!(
            "our CI: its newest run on {commit} has no conclusion ({url}): run it again with \
             `{rerun}`"
        )),
    }
}

/// Whether a run's `path` is [`CI_WORKFLOW`]: GitHub may write it with the
/// ref it ran from (`.github/workflows/ci.yml@main`), or without.
fn is_ci(path: &str) -> bool {
    path.split_once('@').map_or(path, |(file, _)| file) == CI_WORKFLOW
}

/// What a run found: the lines to print, and the errors that fail it.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Each check's passing line, and the commit the reference named.
    pub notes: Vec<String>,
    /// Each check's failure.
    pub errors: Vec<String>,
}

/// Resolves the reference, then reads both checks through `gh`, which
/// takes the API path a `gh api` GET takes, and how much to read, and
/// answers its body.
pub fn run(options: &Options, gh: &dyn Fn(&str, Read) -> Result<String, String>) -> Outcome {
    let repo = &options.repo;
    let reference = &options.reference;
    let mut outcome = Outcome::default();
    let commit = match gh(
        &format!("repos/{repo}/commits/{}", path_part(reference)),
        Read::One,
    )
    .and_then(|body| commit_sha(&body))
    {
        Ok(sha) => sha,
        Err(e) => {
            outcome
                .errors
                .push(format!("{reference} doesn't name a commit of {repo}: {e}"));
            return outcome;
        }
    };
    if &commit != reference {
        outcome.notes.push(format!("{reference} is {commit}"));
    }
    let checks = [
        gh(
            &format!("repos/{repo}/commits/{commit}/statuses?per_page=100"),
            Read::AllPages,
        )
        .and_then(|body| read_statuses(&body, &commit)),
        gh(
            &format!("repos/{repo}/actions/runs?head_sha={commit}&event=push&per_page=100"),
            Read::AllPages,
        )
        .and_then(|body| read_runs(&body, &commit, repo)),
    ];
    for check in checks {
        match check {
            Ok(line) => outcome.notes.push(line),
            Err(e) => outcome.errors.push(e),
        }
    }
    outcome
}

/// `reference` as one part of a URL's path: every byte but an unreserved
/// character (RFC 3986) and `/` percent-encoded, so a `#`, `?` or `%` in a
/// git ref names that ref and not a shorter one, and `feature/x` stays a
/// branch's name.
fn path_part(reference: &str) -> String {
    reference
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// The `sha` of a `repos/<repo>/commits/<ref>` answer.
fn commit_sha(body: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    struct Commit {
        sha: String,
    }
    serde_json::from_str::<Commit>(body)
        .map(|c| c.sha)
        .map_err(|e| format!("the answer doesn't read: {e}"))
}

/// `gh api <path>`, a GET, its body or what `gh` said on failing; with
/// [`Read::AllPages`], every page (`--paginate --slurp`).
///
/// # Errors
///
/// `gh` can't start, or exits with a failure (a missing commit, the
/// network).
pub fn gh_api(path: &str, read: Read) -> Result<String, String> {
    let mut command = std::process::Command::new("gh");
    command.args(["api", "--method", "GET", path]);
    if read == Read::AllPages {
        command.args(["--paginate", "--slurp"]);
    }
    let output = command
        .output()
        .map_err(|e| format!("`gh` doesn't run: {e}"))?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|e| format!("`gh api {path}`: {e}"))
    } else {
        Err(format!(
            "`gh api {path}` failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "4a7b556f837d0de9d864665bead5569b68412fa4";

    fn status(context: &str, state: &str, at: &str) -> String {
        format!(
            r#"{{"context":"{context}","state":"{state}","created_at":"{at}",
                "target_url":"https://github.com/ibasho-corp/visions-of-shuyi/actions/runs/{at}"}}"#
        )
    }

    /// One page of statuses, slurped.
    fn statuses(items: &[String]) -> String {
        format!("[[{}]]", items.join(","))
    }

    fn ci_run(id: u64, path: &str, conclusion: &str, at: &str) -> String {
        let conclusion = if conclusion == "null" {
            "null".to_owned()
        } else {
            format!("\"{conclusion}\"")
        };
        format!(
            r#"{{"id":{id},"name":"CI","path":"{path}","status":"completed",
                "conclusion":{conclusion},"created_at":"{at}",
                "html_url":"https://github.com/ibasho-corp/shuyi-engine/actions/runs/{id}"}}"#
        )
    }

    fn runs(items: &[String]) -> String {
        format!(
            r#"[{{"total_count":{},"workflow_runs":[{}]}}]"#,
            items.len(),
            items.join(",")
        )
    }

    #[test]
    fn the_context_is_the_one_the_game_sets() {
        // game#1426's completion notes: context `visions-of-shuyi`.
        assert_eq!(GAME_CONTEXT, "visions-of-shuyi");
    }

    #[test]
    fn no_status_says_the_game_hasnt_reported() {
        let error = read_statuses("[]", SHA).unwrap_err();
        assert!(
            error.contains("the game hasn't reported on this commit"),
            "{error}"
        );
        assert!(
            error.contains("move its pin here and let its CI pass"),
            "{error}"
        );
    }

    #[test]
    fn a_success_passes_with_its_date_and_run() {
        let json = statuses(&[status(GAME_CONTEXT, "success", "2026-12-01T06:56:22Z")]);
        let line = read_statuses(&json, SHA).unwrap();
        assert!(line.contains("2026-12-01T06:56:22Z"), "{line}");
        assert!(line.contains("actions/runs/2026-12-01T06:56:22Z"), "{line}");
    }

    #[test]
    fn a_newer_failure_over_an_older_success_fails() {
        let json = statuses(&[
            status(GAME_CONTEXT, "failure", "2026-12-01T08:00:00Z"),
            status(GAME_CONTEXT, "success", "2026-12-01T07:00:00Z"),
        ]);
        let error = read_statuses(&json, SHA).unwrap_err();
        assert!(error.contains("`failure`"), "{error}");
        assert!(
            error.contains("actions/runs/2026-12-01T08:00:00Z"),
            "{error}"
        );
    }

    #[test]
    fn the_newest_wins_whatever_the_order_listed() {
        let json = statuses(&[
            status(GAME_CONTEXT, "success", "2026-12-01T07:00:00Z"),
            status(GAME_CONTEXT, "failure", "2026-12-01T08:00:00Z"),
        ]);
        assert!(read_statuses(&json, SHA).is_err());
    }

    #[test]
    fn pending_and_error_fail_naming_the_state() {
        for state in ["pending", "error"] {
            let json = statuses(&[status(GAME_CONTEXT, state, "2026-12-01T07:00:00Z")]);
            let error = read_statuses(&json, SHA).unwrap_err();
            assert!(error.contains(&format!("`{state}`")), "{error}");
        }
    }

    #[test]
    fn another_context_only_is_no_report() {
        let json = statuses(&[status("some-other-game", "success", "2026-12-01T07:00:00Z")]);
        let error = read_statuses(&json, SHA).unwrap_err();
        assert!(error.contains("the game hasn't reported"), "{error}");
    }

    #[test]
    fn the_games_status_past_the_first_page_is_read() {
        let others: Vec<String> = (0..100)
            .map(|i| {
                status(
                    "other",
                    "success",
                    &format!("2026-12-01T09:{:02}:{:02}Z", i / 60, i % 60),
                )
            })
            .collect();
        let json = format!(
            "[[{}],[{}]]",
            others.join(","),
            status(GAME_CONTEXT, "success", "2026-12-01T07:00:00Z")
        );
        assert!(read_statuses(&json, SHA).is_ok());
    }

    #[test]
    fn the_newest_ci_run_is_found_across_pages() {
        let json = format!(
            r#"[{{"workflow_runs":[{}]}},{{"workflow_runs":[{}]}}]"#,
            ci_run(7, CI_WORKFLOW, "success", "2026-12-01T07:00:00Z"),
            ci_run(9, CI_WORKFLOW, "cancelled", "2026-12-01T08:00:00Z"),
        );
        let error = read_runs(&json, SHA, DEFAULT_REPO).unwrap_err();
        assert!(error.contains("actions/runs/9"), "{error}");
    }

    #[test]
    fn no_run_says_the_commit_was_never_pushed_to_main() {
        let error = read_runs(&runs(&[]), SHA, DEFAULT_REPO).unwrap_err();
        assert!(error.contains("never pushed to main"), "{error}");
    }

    #[test]
    fn a_ci_success_passes_naming_the_run() {
        let json = runs(&[ci_run(7, CI_WORKFLOW, "success", "2026-12-01T07:00:00Z")]);
        let line = read_runs(&json, SHA, DEFAULT_REPO).unwrap();
        assert!(line.contains("actions/runs/7"), "{line}");
    }

    #[test]
    fn a_newer_cancelled_over_an_older_success_fails_with_the_rerun() {
        let json = runs(&[
            ci_run(9, CI_WORKFLOW, "cancelled", "2026-12-01T08:00:00Z"),
            ci_run(7, CI_WORKFLOW, "success", "2026-12-01T07:00:00Z"),
        ]);
        let error = read_runs(&json, SHA, DEFAULT_REPO).unwrap_err();
        assert!(error.contains("`cancelled`"), "{error}");
        assert!(error.contains("actions/runs/9"), "{error}");
        assert!(
            error.contains("gh run rerun 9 --repo ibasho-corp/shuyi-engine"),
            "{error}"
        );
    }

    #[test]
    fn skipped_and_failure_fail_naming_the_run() {
        for conclusion in ["skipped", "failure"] {
            let json = runs(&[ci_run(5, CI_WORKFLOW, conclusion, "2026-12-01T07:00:00Z")]);
            let error = read_runs(&json, SHA, DEFAULT_REPO).unwrap_err();
            assert!(error.contains(&format!("`{conclusion}`")), "{error}");
            assert!(error.contains("gh run rerun 5"), "{error}");
        }
    }

    #[test]
    fn a_run_still_going_fails_until_it_ends() {
        let json = runs(&[ci_run(5, CI_WORKFLOW, "null", "2026-12-01T07:00:00Z")
            .replace("\"completed\"", "\"in_progress\"")]);
        let error = read_runs(&json, SHA, DEFAULT_REPO).unwrap_err();
        assert!(error.contains("still `in_progress`"), "{error}");
    }

    #[test]
    fn a_path_with_its_ref_is_still_ci() {
        assert!(is_ci(CI_WORKFLOW));
        assert!(is_ci(".github/workflows/ci.yml@main"));
        assert!(!is_ci(".github/workflows/ci.yml.bak"));
        assert!(!is_ci(".github/workflows/codeql.yml@main"));
        let json = runs(&[
            ci_run(
                9,
                ".github/workflows/ci.yml@main",
                "failure",
                "2026-12-01T08:00:00Z",
            ),
            ci_run(7, CI_WORKFLOW, "success", "2026-12-01T07:00:00Z"),
        ]);
        let error = read_runs(&json, SHA, DEFAULT_REPO).unwrap_err();
        assert!(error.contains("actions/runs/9"), "{error}");
    }

    #[test]
    fn a_run_of_another_workflow_only_is_no_run() {
        let json = runs(&[ci_run(
            3,
            ".github/workflows/codeql.yml",
            "success",
            "2026-12-01T07:00:00Z",
        )]);
        let error = read_runs(&json, SHA, DEFAULT_REPO).unwrap_err();
        assert!(error.contains("no push run of CI"), "{error}");
    }

    /// A fake `gh` answering from a list of paths and bodies, refusing a
    /// list read for less than every page.
    fn fake(answers: Vec<(String, String)>) -> impl Fn(&str, Read) -> Result<String, String> {
        move |path, read| {
            let is_list = path.contains("/statuses") || path.contains("/actions/runs");
            assert_eq!(read == Read::AllPages, is_list, "{path} read as {read:?}");
            answers
                .iter()
                .find(|(p, _)| p == path)
                .map(|(_, body)| body.clone())
                .ok_or_else(|| format!("HTTP 422: no {path}"))
        }
    }

    fn answers_for(
        reference: &str,
        statuses_json: String,
        runs_json: String,
    ) -> Vec<(String, String)> {
        let repo = DEFAULT_REPO;
        vec![
            (
                format!("repos/{repo}/commits/{}", path_part(reference)),
                format!(r#"{{"sha":"{SHA}"}}"#),
            ),
            (
                format!("repos/{repo}/commits/{SHA}/statuses?per_page=100"),
                statuses_json,
            ),
            (
                format!("repos/{repo}/actions/runs?head_sha={SHA}&event=push&per_page=100"),
                runs_json,
            ),
        ]
    }

    fn options(reference: &str) -> Options {
        Options::parse(&[reference.to_owned()]).unwrap()
    }

    #[test]
    fn a_tag_resolves_to_its_commit_and_both_greens_pass() {
        let gh = fake(answers_for(
            "v0.1.0",
            statuses(&[status(GAME_CONTEXT, "success", "2026-12-01T07:00:00Z")]),
            runs(&[ci_run(7, CI_WORKFLOW, "success", "2026-12-01T07:00:00Z")]),
        ));
        let outcome = run(&options("v0.1.0"), &gh);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(outcome.notes[0], format!("v0.1.0 is {SHA}"));
        assert!(outcome.notes[1].starts_with("the game: green"));
        assert!(outcome.notes[2].starts_with("our CI: green"));
    }

    #[test]
    fn one_red_check_fails_and_both_are_named() {
        let gh = fake(answers_for(
            SHA,
            statuses(&[status(GAME_CONTEXT, "success", "2026-12-01T07:00:00Z")]),
            runs(&[ci_run(7, CI_WORKFLOW, "cancelled", "2026-12-01T07:00:00Z")]),
        ));
        let outcome = run(&options(SHA), &gh);
        assert_eq!(outcome.notes.len(), 1, "{:?}", outcome.notes);
        assert!(outcome.notes[0].starts_with("the game: green"));
        assert_eq!(outcome.errors.len(), 1);
        assert!(outcome.errors[0].starts_with("our CI:"));
    }

    #[test]
    fn a_reference_is_encoded_in_the_path_and_kept_in_the_notes() {
        assert_eq!(path_part("release#candidate"), "release%23candidate");
        assert_eq!(path_part("feature/x"), "feature/x");
        assert_eq!(path_part("a?b%c d"), "a%3Fb%25c%20d");
        let gh = fake(answers_for(
            "release#candidate",
            statuses(&[status(GAME_CONTEXT, "success", "2026-12-01T07:00:00Z")]),
            runs(&[ci_run(7, CI_WORKFLOW, "success", "2026-12-01T07:00:00Z")]),
        ));
        let outcome = run(&options("release#candidate"), &gh);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(outcome.notes[0], format!("release#candidate is {SHA}"));
    }

    #[test]
    fn a_reference_that_names_nothing_fails() {
        let gh = fake(Vec::new());
        let outcome = run(&options("v9.9.9"), &gh);
        assert!(outcome.errors[0].contains("v9.9.9 doesn't name a commit"));
    }

    #[test]
    fn options_take_a_repo_in_either_order() {
        let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let parsed = Options::parse(&args(&["--repo", "someone/fork", "v0.1.0"])).unwrap();
        assert_eq!(parsed.repo, "someone/fork");
        assert_eq!(parsed.reference, "v0.1.0");
        assert_eq!(
            Options::parse(&args(&["v0.1.0"])).unwrap().repo,
            DEFAULT_REPO
        );
        assert!(Options::parse(&args(&[])).is_none());
        assert!(Options::parse(&args(&["a", "b"])).is_none());
        assert!(Options::parse(&args(&["v0.1.0", "--repo", "nobody"])).is_none());
        assert!(Options::parse(&args(&["v0.1.0", "--other"])).is_none());
    }
}
