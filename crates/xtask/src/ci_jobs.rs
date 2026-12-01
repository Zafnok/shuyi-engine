//! The CI jobs' ledger, `tools/ci-jobs.ron` (ticket 3593, ADR-0188): each
//! job of `.github/workflows/ci.yml`, the median time it holds a runner, and,
//! for a short one, why it stands alone.
//!
//! The account runs a fixed number of jobs at once, and most of CI's jobs
//! start together, right after `changes`. A job whose work takes seconds
//! still takes a runner, and pays the runner's setup, at that moment. So a
//! job under [`SHORT`] seconds is a step of a host job with the same
//! `needs` (`lint` for a check that builds nothing, `checks` for one that
//! builds the workspace), unless its row says why it can't be: another
//! runner, another token, a reusable workflow's contract, a result job.
//!
//! - `ci-jobs --check` fails a job with no row, a row with no job, and a
//!   short job without a reason. A new job has no measured time yet: its
//!   row holds the time expected of it, and `--measure` replaces it.
//! - `ci-jobs --measure [--runs N] [--branch B]` reads the last N completed
//!   CI runs on pull requests (of branch B), through `gh`, and writes each
//!   job's median back, keeping the reasons.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use serde_norway::Value;

/// The ledger, from the repository's root.
pub const LEDGER: &str = "tools/ci-jobs.ron";

/// The workflow it covers, from the repository's root.
const CI_YML: &str = ".github/workflows/ci.yml";

/// Under this many seconds, a job is short: a step of a host job, or alone
/// for a reason.
pub const SHORT: u32 = 90;

/// How many runs `--measure` reads by default.
const DEFAULT_RUNS: usize = 20;

/// The ledger's header, kept above what `--measure` writes.
const HEADER: &str = "\
// The CI jobs' ledger (ticket 3593, ADR-0188): each job of
// .github/workflows/ci.yml and the seconds it holds a runner (the median, over
// the runs measured, of its longest leg in each). `cargo xtask ci-jobs`
// (crates/xtask/src/ci_jobs.rs) reads it.
//
// - A job under 90 seconds is a step of a host job with the same `needs`:
//   `lint` for a check that builds nothing, `checks` for one that builds the
//   workspace. One that can't be gives its reason in `alone`: another runner,
//   another token, a reusable workflow's contract, a result job.
// - A new job's row holds the time expected of it until it has run;
//   `cargo xtask ci-jobs --measure` writes the measured times, keeping the
//   reasons, and `--check` (the `tickets` job) holds ci.yml to this file.
";

/// `tools/ci-jobs.ron`.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    /// The day the times were measured, `YYYY-MM-DD`.
    pub measured: String,
    /// How many runs they were measured over.
    pub runs: u32,
    /// Each job of `ci.yml`, by its key.
    pub jobs: BTreeMap<String, Row>,
}

/// One job's row.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The seconds it holds a runner.
    pub seconds: u32,
    /// Why it stands alone, though short.
    #[serde(default)]
    pub alone: Option<String>,
}

/// Parses the ledger's text.
pub fn parse(text: &str) -> Result<Ledger, String> {
    ron::from_str(text).map_err(|e| format!("{LEDGER}: {e}"))
}

/// The ledger's text, as `--measure` writes it.
pub fn render(ledger: &Ledger) -> String {
    let mut out = String::from(HEADER);
    out.push_str("(\n");
    let _ = writeln!(out, "    measured: {:?},", ledger.measured);
    let _ = writeln!(out, "    runs: {},", ledger.runs);
    out.push_str("    jobs: {\n");
    for (job, row) in &ledger.jobs {
        match &row.alone {
            Some(why) => {
                let _ = writeln!(
                    out,
                    "        {job:?}: (seconds: {}, alone: Some({why:?})),",
                    row.seconds
                );
            }
            None => {
                let _ = writeln!(out, "        {job:?}: (seconds: {}),", row.seconds);
            }
        }
    }
    out.push_str("    },\n)\n");
    out
}

/// The keys of `ci.yml`'s `jobs`.
pub fn ci_job_keys(ci_yml: &str) -> Result<Vec<String>, String> {
    let yaml: Value = serde_norway::from_str(ci_yml).map_err(|e| format!("{CI_YML}: {e}"))?;
    let jobs = yaml["jobs"]
        .as_mapping()
        .ok_or_else(|| format!("{CI_YML}: no `jobs` mapping"))?;
    jobs.keys()
        .map(|key| {
            key.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{CI_YML}: a job's key isn't text"))
        })
        .collect()
}

/// What `ci.yml`'s jobs and the ledger disagree on: a job with no row, a row
/// with no job, a short job without a reason.
pub fn check(ci_yml: &str, ledger: &Ledger) -> Vec<String> {
    let keys = match ci_job_keys(ci_yml) {
        Ok(keys) => keys,
        Err(error) => return vec![error],
    };
    let mut errors = Vec::new();
    for key in &keys {
        match ledger.jobs.get(key) {
            None => errors.push(format!(
                "{CI_YML}'s job `{key}` has no row in {LEDGER}: add `\"{key}\": (seconds: <the \
                 seconds expected of it>)`. A job expected under {SHORT} seconds is a step of \
                 `lint` (it builds nothing) or `checks` (it builds the workspace) instead \
                 (ADR-0188); `cargo xtask ci-jobs --measure` writes its time once it has run"
            )),
            Some(row) if row.seconds < SHORT && row.alone.is_none() => errors.push(format!(
                "{CI_YML}'s job `{key}` holds a runner {} seconds, under {SHORT}: make it a step \
                 of `lint` (it builds nothing) or `checks` (it builds the workspace), or say in \
                 its row of {LEDGER} why it stands alone (`alone: Some(\"...\")`, ADR-0188)",
                row.seconds
            )),
            Some(_) => {}
        }
    }
    for job in ledger.jobs.keys() {
        if !keys.contains(job) {
            errors.push(format!("{LEDGER}'s row `{job}` names no job of {CI_YML}"));
        }
    }
    errors
}

/// The `ci.yml` key a job's name in the jobs API belongs to: the caller's
/// name of a reusable workflow's job (`fuzz / fuzz (pack)`), without a
/// matrix leg's values (`tutorial (1/2)`).
pub fn key_of(name: &str) -> &str {
    let caller = name.split_once(" / ").map_or(name, |(caller, _)| caller);
    caller
        .split_once(" (")
        .map_or(caller, |(key, _)| key)
        .trim()
}

/// Each key's seconds from runs of `(job name, seconds)`: the median, over
/// the runs a key ran in, of its longest leg in each.
pub fn medians(runs: &[Vec<(String, u32)>]) -> BTreeMap<String, u32> {
    let mut per_key: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for run in runs {
        let mut longest: BTreeMap<&str, u32> = BTreeMap::new();
        for (name, seconds) in run {
            let entry = longest.entry(key_of(name)).or_default();
            *entry = (*entry).max(*seconds);
        }
        for (key, seconds) in longest {
            per_key.entry(key.to_owned()).or_default().push(seconds);
        }
    }
    per_key
        .into_iter()
        .map(|(key, mut times)| {
            times.sort_unstable();
            let mid = times.len() / 2;
            let median = if times.len() % 2 == 0 {
                (times[mid - 1] + times[mid]).div_ceil(2)
            } else {
                times[mid]
            };
            (key, median)
        })
        .collect()
}

/// The ledger with the measured times put in: a job of `ci.yml` measured
/// takes its median, one not measured keeps its row, a row of no job goes,
/// and every reason stays.
pub fn merge(
    old: &Ledger,
    keys: &[String],
    measured: &BTreeMap<String, u32>,
    day: &str,
    runs: u32,
) -> Ledger {
    let jobs = keys
        .iter()
        .filter_map(|key| {
            let alone = old.jobs.get(key).and_then(|row| row.alone.clone());
            let seconds = measured
                .get(key)
                .copied()
                .or_else(|| old.jobs.get(key).map(|row| row.seconds))?;
            Some((key.clone(), Row { seconds, alone }))
        })
        .collect();
    Ledger {
        measured: day.to_owned(),
        runs,
        jobs,
    }
}

/// `cargo xtask ci-jobs (--check | --measure [--runs N] [--branch B])`.
pub fn run(root: &Path, args: &[String]) -> Result<(), Vec<String>> {
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|e| vec![format!("{path}: {e}")])
    };
    let ci_yml = read(CI_YML)?;
    let ledger = parse(&read(LEDGER)?).map_err(|e| vec![e])?;
    match args.first().map(String::as_str) {
        Some("--check") if args.len() == 1 => {
            let errors = check(&ci_yml, &ledger);
            if errors.is_empty() {
                Ok(())
            } else {
                Err(errors)
            }
        }
        Some("--measure") => {
            let mut runs = DEFAULT_RUNS;
            let mut branch = None;
            let mut rest = args[1..].iter();
            while let Some(flag) = rest.next() {
                match (flag.as_str(), rest.next()) {
                    ("--runs", Some(n)) => {
                        runs = n
                            .parse()
                            .map_err(|_| vec![format!("--runs: `{n}` isn't a number")])?;
                    }
                    ("--branch", Some(b)) => branch = Some(b.clone()),
                    _ => return Err(vec![format!("ci-jobs --measure: unknown `{flag}`")]),
                }
            }
            let measured = measure(root, runs, branch.as_deref()).map_err(|e| vec![e])?;
            let keys = ci_job_keys(&ci_yml).map_err(|e| vec![e])?;
            let count = u32::try_from(measured.runs).unwrap_or(u32::MAX);
            let new = merge(&ledger, &keys, &measured.seconds, &measured.day, count);
            std::fs::write(root.join(LEDGER), render(&new))
                .map_err(|e| vec![format!("{LEDGER}: {e}")])?;
            let _ = writeln!(
                std::io::stdout().lock(),
                "{LEDGER}: {} jobs over {count} runs",
                new.jobs.len()
            );
            let errors = check(&ci_yml, &new);
            if errors.is_empty() {
                Ok(())
            } else {
                Err(errors)
            }
        }
        _ => Err(vec![
            "usage: cargo xtask ci-jobs (--check | --measure [--runs N] [--branch B])".into(),
        ]),
    }
}

/// Runs `gh` in `root`, giving its standard output.
fn gh(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("gh")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("`gh` is not available ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "`gh {}` failed ({})",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// What `--measure` read.
struct Measured {
    /// How many runs.
    runs: usize,
    /// The day of the newest, `YYYY-MM-DD`.
    day: String,
    /// Each key's seconds ([`medians`]).
    seconds: BTreeMap<String, u32>,
}

/// The last `count` completed CI runs on pull requests that passed or
/// failed (of `branch`), and each one's jobs that ran with their seconds.
fn measure(root: &Path, count: usize, branch: Option<&str>) -> Result<Measured, String> {
    let mut query =
        "repos/{owner}/{repo}/actions/workflows/ci.yml/runs?event=pull_request&status=completed&per_page=100"
            .to_owned();
    if let Some(branch) = branch {
        let _ = write!(query, "&branch={branch}");
    }
    let ids = gh(
        root,
        &[
            "api",
            &query,
            "--jq",
            ".workflow_runs[] | select(.conclusion == \"success\" or .conclusion == \"failure\") | \"\\(.id) \\(.created_at)\"",
        ],
    )?;
    let ids: Vec<(&str, &str)> = ids
        .lines()
        .filter_map(|line| line.split_once(' '))
        .take(count)
        .collect();
    let Some((_, newest)) = ids.first() else {
        return Err("no completed CI run on a pull request to measure".into());
    };
    let day = newest.get(..10).unwrap_or(newest).to_owned();
    let mut runs = Vec::new();
    for (id, _) in &ids {
        let jobs = gh(
            root,
            &[
                "api",
                "--paginate",
                &format!("repos/{{owner}}/{{repo}}/actions/runs/{id}/jobs?per_page=100"),
                "--jq",
                ".jobs[] | select(.conclusion != \"skipped\" and .started_at != null and .completed_at != null) | \"\\(.name)\\t\\((.completed_at | fromdateiso8601) - (.started_at | fromdateiso8601))\"",
            ],
        )?;
        runs.push(parse_jobs(&jobs));
    }
    Ok(Measured {
        runs: ids.len(),
        day,
        seconds: medians(&runs),
    })
}

/// `name<TAB>seconds` lines into pairs; a line that isn't one is skipped.
fn parse_jobs(text: &str) -> Vec<(String, u32)> {
    text.lines()
        .filter_map(|line| {
            let (name, seconds) = line.rsplit_once('\t')?;
            Some((name.to_owned(), seconds.trim().parse().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledger(rows: &[(&str, u32, Option<&str>)]) -> Ledger {
        Ledger {
            measured: "2026-12-01".into(),
            runs: 3,
            jobs: rows
                .iter()
                .map(|(job, seconds, alone)| {
                    (
                        (*job).to_owned(),
                        Row {
                            seconds: *seconds,
                            alone: alone.map(str::to_owned),
                        },
                    )
                })
                .collect(),
        }
    }

    const CI: &str = "jobs:\n  changes:\n    uses: ./x.yml\n  lint:\n    runs-on: ubuntu-latest\n  test:\n    runs-on: ubuntu-latest\n";

    #[test]
    fn a_ledger_that_covers_every_job_passes() {
        let ok = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("lint", 110, None),
            ("test", 600, None),
        ]);
        assert_eq!(check(CI, &ok), Vec::<String>::new());
    }

    #[test]
    fn a_job_with_no_row_fails() {
        let missing = ledger(&[("changes", 7, Some("the classifier")), ("lint", 110, None)]);
        let errors = check(CI, &missing);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("job `test` has no row"), "{}", errors[0]);
    }

    #[test]
    fn a_row_with_no_job_fails() {
        let extra = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("lint", 110, None),
            ("test", 600, None),
            ("fmt", 18, Some("x")),
        ]);
        let errors = check(CI, &extra);
        assert_eq!(
            errors,
            [format!("{LEDGER}'s row `fmt` names no job of {CI_YML}")]
        );
    }

    #[test]
    fn a_short_job_without_a_reason_fails_and_names_the_hosts() {
        let short = ledger(&[
            ("changes", 7, None),
            ("lint", 110, None),
            ("test", 600, None),
        ]);
        let errors = check(CI, &short);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("`changes` holds a runner 7 seconds"),
            "{}",
            errors[0]
        );
        assert!(errors[0].contains("`lint`") && errors[0].contains("`checks`"));
    }

    #[test]
    fn the_threshold_is_exclusive() {
        let at = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("lint", SHORT, None),
            ("test", SHORT - 1, None),
        ]);
        let errors = check(CI, &at);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("`test`"), "{}", errors[0]);
    }

    #[test]
    fn a_name_maps_to_its_key() {
        assert_eq!(key_of("tutorial (1/2)"), "tutorial");
        assert_eq!(key_of("fuzz / fuzz (pack)"), "fuzz");
        assert_eq!(key_of("export (web) / export (web)"), "export");
        assert_eq!(key_of("changes / detect"), "changes");
        assert_eq!(key_of("ci-result"), "ci-result");
    }

    #[test]
    fn a_key_takes_the_median_of_its_longest_leg() {
        let runs = vec![
            vec![
                ("tutorial (1/2)".into(), 300),
                ("tutorial (2/2)".into(), 500),
            ],
            vec![
                ("tutorial (1/2)".into(), 400),
                ("tutorial (2/2)".into(), 350),
            ],
            vec![("tutorial (1/2)".into(), 600), ("lint".into(), 100)],
        ];
        let got = medians(&runs);
        assert_eq!(got["tutorial"], 500);
        assert_eq!(got["lint"], 100);
        let even = medians(&[vec![("x".into(), 10)], vec![("x".into(), 21)]]);
        assert_eq!(even["x"], 16);
    }

    #[test]
    fn a_measure_keeps_the_reasons_and_drops_gone_jobs() {
        let old = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("fmt", 18, None),
            ("test", 600, None),
        ]);
        let keys = ["changes".to_owned(), "lint".to_owned(), "test".to_owned()];
        let measured = BTreeMap::from([("changes".to_owned(), 8), ("lint".to_owned(), 105)]);
        let new = merge(&old, &keys, &measured, "2026-12-02", 5);
        assert_eq!(
            new,
            Ledger {
                measured: "2026-12-02".into(),
                runs: 5,
                ..ledger(&[
                    ("changes", 8, Some("the classifier")),
                    ("lint", 105, None),
                    ("test", 600, None),
                ])
            }
        );
    }

    #[test]
    fn the_rendered_ledger_reads_back() {
        let one = ledger(&[
            ("changes", 7, Some("the \"classifier\"")),
            ("test", 600, None),
        ]);
        assert_eq!(parse(&render(&one)).unwrap(), one);
    }

    #[test]
    fn job_lines_parse() {
        assert_eq!(
            parse_jobs("fuzz / fuzz (pack)\t331\nbad line\nlint\t\n"),
            [("fuzz / fuzz (pack)".to_owned(), 331)]
        );
    }

    /// The real `ci.yml` and the real ledger agree (ADR-0188).
    #[test]
    fn ci_yml_keeps_to_the_ledger() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ci = std::fs::read_to_string(root.join(CI_YML)).unwrap();
        let ledger = parse(&std::fs::read_to_string(root.join(LEDGER)).unwrap()).unwrap();
        let errors = check(&ci, &ledger);
        assert!(errors.is_empty(), "{errors:#?}");
    }
}
