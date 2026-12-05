//! The tests of `conflict-report` (ticket 3571): its parts on fixed data,
//! the replay in a repository made here, and the backtest on the fixture.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tickets::footprint::{Repo, Resources};

fn merged(number: u64, created: &str, merged: &str) -> TicketPr {
    TicketPr {
        number,
        ticket: format!("{}", 2000 + number),
        created: format!("2026-11-{created}Z"),
        merged: format!("2026-11-{merged}Z"),
        squash: String::new(),
    }
}

#[test]
fn two_prs_are_concurrent_when_the_later_opened_before_the_earlier_merged() {
    let prs = [
        merged(1, "01T10:00:00", "02T10:00:00"),
        // Opened before #1 merged.
        merged(2, "02T09:59:59", "03T10:00:00"),
        // Opened as #1 merged: not concurrent with it.
        merged(3, "02T10:00:00", "04T10:00:00"),
        merged(4, "05T10:00:00", "06T10:00:00"),
    ];
    assert_eq!(concurrent(&prs), [(0, 1), (1, 2)]);
}

#[test]
fn gh_lists_the_ticket_prs_in_the_order_they_merged() {
    let json = r#"[
        {"number": 9, "title": "[3571] Later", "createdAt": "2026-11-02T00:00:00Z",
         "mergedAt": "2026-11-05T00:00:00Z", "mergeCommit": {"oid": "b"}},
        {"number": 8, "title": "Ticket 3571: no work", "createdAt": "2026-11-01T00:00:00Z",
         "mergedAt": "2026-11-01T00:00:00Z", "mergeCommit": {"oid": "x"}},
        {"number": 7, "title": "[3568] Earlier", "createdAt": "2026-11-01T00:00:00Z",
         "mergedAt": "2026-11-03T00:00:00Z", "mergeCommit": {"oid": "a"}}
    ]"#;
    let prs = ticket_prs(json).unwrap();
    let numbers: Vec<(u64, &str, &str)> = prs
        .iter()
        .map(|p| (p.number, p.ticket.as_str(), p.squash.as_str()))
        .collect();
    assert_eq!(numbers, [(7, "3568", "a"), (9, "3571", "b")]);
}

fn facts(number: u64, files: &[&str]) -> Facts {
    Facts {
        number,
        ticket: format!("{}", 2000 + number),
        merged: format!("2026-11-{number:02}"),
        files: files.iter().map(|f| (*f).to_string()).collect(),
    }
}

fn pair(a: u64, b: u64, conflicted: &[&str]) -> Pair {
    Pair {
        a,
        b,
        conflicted: conflicted.iter().map(|f| (*f).to_string()).collect(),
    }
}

#[test]
fn a_files_rate_counts_the_pairs_where_both_touch_it() {
    let history = History {
        prs: vec![
            facts(1, &["v.json", "a.rs"]),
            facts(2, &["v.json", "b.rs"]),
            facts(3, &["v.json", "a.rs"]),
        ],
        pairs: vec![
            pair(1, 2, &["v.json"]),
            pair(1, 3, &["v.json"]),
            pair(2, 3, &[]),
        ],
        ..History::default()
    };
    let rates = file_rates(&history);
    assert_eq!(
        rates,
        [
            FileRate {
                path: "v.json".to_string(),
                conflicts: 2,
                support: 3,
            },
            FileRate {
                path: "a.rs".to_string(),
                conflicts: 0,
                support: 1,
            },
        ]
    );
    assert_eq!(rates[0].permille(), 666);
}

#[test]
fn renumbers_are_named_in_the_subject_and_counted_by_week() {
    assert!(is_renumber("Renumber ADR 0190 to 0191"));
    assert!(is_renumber("[3568] re-number the ticket: main took 3567"));
    assert!(is_renumber("ADR-0182: main took 0181"));
    assert!(!is_renumber("[3571] Number the pairs"));
    assert_eq!(week_of("2026-12-05").as_deref(), Some("2026-11-30"));
    assert_eq!(week_of("2026-11-30").as_deref(), Some("2026-11-30"));
    assert_eq!(week_of("2027-01-03").as_deref(), Some("2026-12-28"));
    assert_eq!(week_of("2024-03-01").as_deref(), Some("2024-02-26"));
    assert_eq!(week_of("soon"), None);
    let log = "2026-12-05\tRenumber 3601\n2026-12-01\tmain took 0190\n\
               2026-11-28\trenumber 2001\n2026-12-02\tUnrelated\n";
    let weeks = renumbers(log, Some("2026-11-29"));
    assert_eq!(
        weeks.into_iter().collect::<Vec<_>>(),
        [("2026-11-30".to_string(), 2)]
    );
}

#[test]
fn the_options_take_a_day_and_refuse_anything_else() {
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    assert_eq!(
        Options::parse(&args(&["--since", "2026-11-01", "--json"])),
        Some(Options {
            since: Some("2026-11-01".to_string()),
            json: true,
            ..Options::default()
        })
    );
    assert_eq!(Options::parse(&args(&["--since", "Monday"])), None);
    assert_eq!(Options::parse(&args(&["--weights"])), None);
    // The fixture and the precisions are the whole history's.
    for write in ["--write-fixture", "--write-precision"] {
        assert_eq!(
            Options::parse(&args(&["--since", "2026-11-01", write])),
            None
        );
        assert!(Options::parse(&args(&[write])).is_some());
    }
}

/// The repository's resources.
fn resources() -> Resources {
    let text = fs::read_to_string(root().join(footprint::RESOURCES)).unwrap();
    Resources::parse(&text).unwrap()
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_backtest_halves_the_pairs_in_the_order_they_merged() {
    let history = History {
        prs: vec![
            facts(1, &["crates/cli/schemas/versions.json"]),
            facts(2, &["crates/cli/schemas/versions.json"]),
            facts(3, &["a.rs"]),
            facts(4, &["a.rs"]),
            facts(5, &["b.rs"]),
        ],
        pairs: vec![
            pair(1, 2, &["crates/cli/schemas/versions.json"]),
            pair(2, 3, &[]),
            pair(3, 4, &["a.rs"]),
            pair(4, 5, &[]),
            pair(3, 5, &[]),
        ],
        ..History::default()
    };
    let result = backtest::backtest(&history, &resources(), &|_| None);
    assert_eq!(result.cut, "2026-11-04");
    let earlier = backtest::Score {
        pairs: 2,
        conflicts: 1,
        held: 1,
        caught: 1,
    };
    let later = backtest::Score {
        pairs: 3,
        conflicts: 1,
        held: 0,
        caught: 0,
    };
    assert_eq!(result.registry, [earlier, later]);
    assert_eq!(result.unpredicted, 5);
}

/// `git <args>` in `dir`, its output trimmed.
fn run(dir: &Path, args: &[&str]) -> String {
    replay::git(dir, args).unwrap().trim().to_string()
}

/// A commit of `f` holding `text` on the branch checked out in `dir`.
fn commit(dir: &Path, text: &str, message: &str) -> String {
    fs::write(dir.join("f"), text).unwrap();
    run(dir, &["add", "f"]);
    run(dir, &["commit", "-q", "-m", message]);
    run(dir, &["rev-parse", "HEAD"])
}

/// A repository with `main` and three PRs, all writing `f`, whose squash
/// commits landed in order: #1 (A); #2 (B), which merged `main` after A;
/// and #3 (C), rebased onto A. Its PRs, and C's head before the rebase.
fn three_prs(name: &str) -> (PathBuf, Vec<TicketPr>, String) {
    let dir = std::env::temp_dir().join(format!("xtask-conflict-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    run(&dir, &["init", "-q", "-b", "main"]);
    run(&dir, &["config", "user.name", "t"]);
    run(&dir, &["config", "user.email", "t@example.com"]);
    run(&dir, &["config", "commit.gpgsign", "false"]);
    commit(&dir, "base\n", "M0");
    run(&dir, &["switch", "-q", "-c", "a"]);
    let a1 = commit(&dir, "A\n", "A1");
    run(&dir, &["switch", "-q", "-c", "b", "main"]);
    commit(&dir, "B\n", "B1");
    run(&dir, &["switch", "-q", "-c", "c", "main"]);
    let c1 = commit(&dir, "C\n", "C1");
    run(&dir, &["switch", "-q", "main"]);
    let m1 = commit(&dir, "A\n", "[2001] A (#1)");
    run(&dir, &["switch", "-q", "b"]);
    // B merges main, whatever `merge.ff` says, and settles the conflict.
    let _ = replay::git(&dir, &["merge", "-q", "--no-ff", "main"]);
    let b2 = commit(&dir, "AB\n", "Merge main");
    let parents = run(&dir, &["rev-list", "--parents", "-n", "1", &b2]);
    assert_eq!(
        parents.split(' ').count(),
        3,
        "B's merge of main: {parents}"
    );
    run(&dir, &["switch", "-q", "-c", "c2", "main"]);
    let c2 = commit(&dir, "C\n", "C1, rebased");
    run(&dir, &["switch", "-q", "main"]);
    let m2 = commit(&dir, "AB\n", "[2002] B (#2)");
    let m3 = commit(&dir, "C\n", "[2003] C (#3)");
    for (n, head) in [(1, &a1), (2, &b2), (3, &c2)] {
        run(&dir, &["update-ref", &format!("refs/pull/{n}/head"), head]);
    }
    let mut prs = vec![
        merged(1, "01T00:00:00", "02T00:00:00"),
        merged(2, "01T01:00:00", "03T00:00:00"),
        merged(3, "01T02:00:00", "04T00:00:00"),
    ];
    for (pr, squash) in prs.iter_mut().zip([m1, m2, m3]) {
        pr.squash = squash;
    }
    (dir, prs, c1)
}

/// The pairs `prs` replay to in `dir`'s clone, with `pushes` as each PR's
/// force-pushes.
fn replayed(
    dir: &Path,
    prs: &[TicketPr],
    pushes: &(dyn Fn(u64) -> Result<Vec<replay::ForcePush>, String> + Sync),
) -> (History, Vec<Unreplayable>) {
    let clone_dir = dir.with_extension("git");
    let _ = fs::remove_dir_all(&clone_dir);
    let url = dir.to_string_lossy().into_owned();
    let clone = replay::Clone::open(dir, &url, Some(&clone_dir)).unwrap();
    let out = replay_pairs(&clone, prs, pushes);
    drop(clone);
    let _ = fs::remove_dir_all(&clone_dir);
    let _ = fs::remove_dir_all(dir);
    out
}

#[test]
fn two_branches_replay_to_their_conflict_from_their_own_heads() {
    let (dir, prs, _) = three_prs("two");
    let (history, unreplayable) = replayed(&dir, &prs[..2], &|_| Ok(Vec::new()));
    // B's head holds its merge of A, settled: B's commit before it
    // conflicts with A.
    assert_eq!(history.pairs, [pair(1, 2, &["f"])]);
    assert_eq!(unreplayable, []);
    assert_eq!(history.prs[0].files, ["f"]);
}

#[test]
fn a_rebased_pr_replays_from_its_head_before_the_force_push() {
    let (dir, prs, c1) = three_prs("rebased");
    let c2 = prs[2].number;
    let (history, unreplayable) = replayed(&dir, &prs, &move |n| {
        // The force-push's after is the rebased head the clone fetched.
        Ok(if n == c2 {
            vec![(c1.clone(), "refs/pull/3/head".to_string())]
        } else {
            Vec::new()
        })
    });
    assert_eq!(unreplayable, []);
    assert!(history.pairs.contains(&pair(1, 3, &["f"])), "{history:?}");
}

#[test]
fn a_rebased_pr_without_its_earlier_head_is_unreplayable_never_clean() {
    let (dir, prs, _) = three_prs("lost");
    let (history, unreplayable) = replayed(&dir, &prs, &|_| Ok(Vec::new()));
    assert!(!history.pairs.iter().any(|p| (p.a, p.b) == (1, 3)));
    assert_eq!(
        unreplayable,
        [Unreplayable {
            a: 1,
            b: 3,
            why: "rebased onto A, and no force-push says from where".to_string(),
        }]
    );
    // C rebased onto A, not B: against B it replays.
    assert!(history.pairs.iter().any(|p| (p.a, p.b) == (2, 3)));
}

/// The fixture `--write-fixture` wrote.
fn fixture() -> History {
    let text = fs::read_to_string(root().join(FIXTURE)).unwrap();
    ron::from_str(&text).unwrap()
}

/// The registry rule on the fixture, as of this PR: it caught 73 of the 219
/// conflicted pairs (0.333), holding 215 of the 1,496 pairs apart (0.143).
/// The study's 0.61 at 0.126 held only to 2026-11-28, and only of the
/// conflicts outside `tickets/` and `docs/adr/` (0.589 at 0.151 here).
const REGISTRY_RECALL: usize = 333;
const REGISTRY_HELD: usize = 143;

fn registry(history: &History, resources: &Resources) -> backtest::Score {
    let result = backtest::backtest(history, resources, &|_| None);
    let [mut score, later] = result.registry;
    score.pairs += later.pairs;
    score.conflicts += later.conflicts;
    score.held += later.held;
    score.caught += later.caught;
    score
}

#[test]
fn the_registry_rule_keeps_its_measured_recall_on_the_fixture() {
    let history = fixture();
    let score = registry(&history, &resources());
    assert_eq!(score.pairs, history.pairs.len());
    assert!(
        score.recall_permille() >= REGISTRY_RECALL,
        "the registry rule caught {} of {} conflicted pairs, under {REGISTRY_RECALL} permille: \
         did a registry, golden or snapshot resource of tools/resources.ron lose a path?",
        score.caught,
        score.conflicts
    );
    assert!(score.held_permille() <= REGISTRY_HELD, "{score:?}");
    // A resource taken out loses recall, and the test above fails.
    let mut fewer = resources();
    fewer.entries.retain(|r| r.id != "golden:template-plans");
    assert!(registry(&history, &fewer).recall_permille() < REGISTRY_RECALL);
}

/// The rule's resources that each held a conflicted pair of the fixture
/// apart: the rule's recall rests on each, and two of them can cover one
/// pair, so the recall alone doesn't miss one taken out.
const RULE_RESOURCES: [&str; 8] = [
    "golden:formats",
    "golden:template-plans",
    "registry:api-listing",
    "registry:contract-version",
    "registry:gates",
    "registry:pack-version",
    "registry:xtask-deps",
    "snapshot:pack",
];

#[test]
fn each_resource_the_rule_caught_with_still_holds_a_conflicted_pair() {
    let history = fixture();
    let prs = history.by_number();
    let resources = resources();
    for id in RULE_RESOURCES {
        let resource = resources
            .get(id)
            .unwrap_or_else(|| panic!("{id} left tools/resources.ron"));
        let touches = |files: &[String]| {
            files.iter().any(|f| {
                resource
                    .paths
                    .iter()
                    .any(|g| crate::docs_rules::matches(g, f))
            })
        };
        let held = history.pairs.iter().any(|p| {
            !p.conflicted.is_empty() && touches(&prs[&p.a].files) && touches(&prs[&p.b].files)
        });
        assert!(
            held,
            "{id} no longer holds a conflicted pair of the fixture apart"
        );
    }
}

/// 3568's predictor on the fixture, as of this PR: it caught 149 of the 219
/// conflicted pairs, holding 832 of the 1,496 apart.
const PREDICTOR_RECALL: usize = 680;

#[test]
fn the_predictor_keeps_its_measured_recall_on_the_fixture() {
    let history = fixture();
    let resources = resources();
    let template = fs::read_to_string(root().join("tickets/TEMPLATE.md")).unwrap();
    let repo = Repo {
        tracked: history.tracked.clone(),
        crates: history.crates.clone(),
        template,
        history: history.commit_areas.clone(),
    };
    let result = backtest::backtest(&history, &resources, &|id| {
        let (touches, body) = footprint::read_ticket(&root(), id).ok()?;
        Some(footprint::predict(id, &touches, &body, &resources, &repo))
    });
    assert_eq!(result.unpredicted, 0);
    let [earlier, later] = result.predictor;
    let caught = earlier.caught + later.caught;
    let conflicts = earlier.conflicts + later.conflicts;
    assert!(
        caught * 1000 / conflicts >= PREDICTOR_RECALL,
        "3568's predictor caught {caught} of {conflicts} conflicted pairs, under \
         {PREDICTOR_RECALL} permille"
    );
}
