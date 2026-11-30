//! `changes` over a fake feed (`fixture.json`, newest first: E4 at `d1…`
//! with a `Behaviour:` line alone, E3 quiet at `c1…` and `c3…`, E2 at
//! `b1…` to `b3…` tagged `v0.2.0` with the API, a `Breaking:` line and a
//! migration, E1 the feed's first at `a1…`, quiet) and a scratch game.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::contract::cli::without_project;

/// The fixture feed CI's `templates` job reads too.
const FIXTURE: &str = include_str!("fixture.json");

/// A sha of the fixture: `pair` twenty times.
fn sha(pair: &str) -> String {
    pair.repeat(20)
}

/// A fresh empty folder under the system temp folder.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-changes-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A `Cargo.lock` whose engine crates come from `sources` (`None`: a path),
/// beside the game's own package.
fn lock(sources: &[(&str, Option<&str>)]) -> String {
    let mut out = "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\n".to_owned();
    for (name, source) in sources {
        let _ = write!(
            out,
            "\n[[package]]\nname = \"{name}\"\nversion = \"0.2.0\"\n"
        );
        if let Some(source) = source {
            let _ = writeln!(out, "source = \"{source}\"");
        }
    }
    out
}

/// The git source of a lock at `sha`.
fn git(sha: &str) -> String {
    format!("git+https://github.com/ibasho-corp/shuyi-engine?branch=main#{sha}")
}

/// A scratch game with the fixture feed as `feed.json`, its engine crates
/// from `source` (`None`: a path), and the migration's `find` string in
/// `src/lib.rs` (line 3, column 13) and in folders the walk skips.
fn game(name: &str, source: Option<&str>) -> PathBuf {
    let dir = scratch(name);
    fs::write(
        dir.join("Cargo.lock"),
        lock(&[("shuyi", source), ("shuyi-core", source)]),
    )
    .unwrap();
    fs::write(dir.join("feed.json"), FIXTURE).unwrap();
    fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    let write = |path: &str, text: &str| {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(
        "src/lib.rs",
        "use shuyi::core::Timer;\n\nfn t() { let t = Timer::new(60); }\n",
    );
    write("target/debug/build/x.rs", "Timer::new(60)\n");
    write(".git/x.rs", "Timer::new(60)\n");
    write(
        "engine/Cargo.toml",
        "[workspace]\nmembers = [\"crates/*\"]\n",
    );
    write("engine/crates/core/src/lib.rs", "Timer::new(60)\n");
    write("notes.md", "Timer::new(60)\n");
    dir
}

/// `changes` in `dir` with `from` and the scratch game's feed.
fn run(dir: &Path, from: Option<&str>) -> Answer<ChangesOutput> {
    let input = ChangesInput {
        from: from.map(str::to_owned),
        feed: Some("feed.json".to_owned()),
        ..ChangesInput::default()
    };
    changes(&input, dir)
}

/// The `to` of each listed entry's, and whether it is partial.
fn listed(answer: &Answer<ChangesOutput>) -> Vec<(String, bool)> {
    let output = answer.result.as_ref().expect("a result");
    output
        .entries
        .iter()
        .map(|e| (e.to.clone(), e.partial))
        .collect()
}

#[test]
fn the_lock_gives_a_revision_a_release_a_checkout_or_says_why_not() {
    let rev = git(&sha("b2"));
    assert_eq!(
        lock::pin(&lock(&[("shuyi", Some(&rev)), ("shuyi-core", Some(&rev))])),
        Ok(Pin::Rev(sha("b2")))
    );
    let release = "registry+https://github.com/rust-lang/crates.io-index";
    let sparse = "sparse+https://index.crates.io/";
    assert_eq!(
        lock::pin(&lock(&[
            ("shuyi", Some(release)),
            ("shuyi-ui", Some(sparse))
        ])),
        Ok(Pin::Release("0.2.0".to_owned()))
    );
    assert_eq!(
        lock::pin(&lock(&[("shuyi", None), ("shuyi-app", None)])),
        Ok(Pin::Path)
    );
    let other = git(&sha("c3"));
    let two = lock::pin(&lock(&[
        ("shuyi", Some(&rev)),
        ("shuyi-core", Some(&other)),
    ]))
    .unwrap_err();
    assert!(two.contains("two pins"), "{two}");
    assert!(two.contains("shuyi at commit b2b2b2b2b2b2"), "{two}");
    assert!(two.contains("shuyi-core at commit c3c3c3c3c3c3"), "{two}");
    // A crate named like the engine's that isn't one of them doesn't count.
    let none = lock::pin(&lock(&[("shuyi-gone", Some(&rev))])).unwrap_err();
    assert!(none.contains("names no engine crate"), "{none}");
    assert!(lock::pin("[[package]]\nname = 3").is_err());
    assert_eq!(lock::engine_packages()[..2], ["shuyi", "shuyi-core"]);
}

#[test]
fn a_revision_is_a_sha_of_seven_hex_digits_at_least_or_a_version() {
    assert_eq!(Rev::parse("0.2.0"), Some(Rev::Version("0.2.0".to_owned())));
    assert_eq!(
        Rev::parse("v10.0.12"),
        Some(Rev::Version("10.0.12".to_owned()))
    );
    assert_eq!(Rev::parse("ABCDEF1"), Some(Rev::Sha("abcdef1".to_owned())));
    for wrong in ["abcdef", "0.2", "0.2.x", "main", "", &"a".repeat(41)] {
        assert_eq!(Rev::parse(wrong), None, "{wrong}");
    }
}

#[test]
fn a_pin_is_found_by_its_sha_a_prefix_or_its_tag() {
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let at = |rev: Rev| locate(&feed.entries, &rev).unwrap();
    let b2 = Some(Place {
        entry: 2,
        commit: 1,
    });
    assert_eq!(at(Rev::Sha(sha("b2"))), b2);
    assert_eq!(at(Rev::Sha("b2b2b2b".to_owned())), b2);
    assert_eq!(
        at(Rev::Version("0.2.0".to_owned())),
        Some(Place {
            entry: 2,
            commit: 2
        })
    );
    assert_eq!(at(Rev::Version("0.9.0".to_owned())), None);
    assert_eq!(at(Rev::Sha("0123456".to_owned())), None);
    // A prefix two commits share names neither.
    let mut twins = feed.clone();
    twins.entries[0].commits[0].sha = format!("b2b2b2b9{}", "0".repeat(32));
    let error = locate(&twins.entries, &Rev::Sha("b2b2b2b".to_owned())).unwrap_err();
    assert!(error.contains("names 2 commits"), "{error}");
}

#[test]
fn a_game_pinned_inside_an_entry_hears_it_partial_and_every_entry_after() {
    let dir = game("pinned", Some(&git(&sha("b2"))));
    let answer = run(&dir, None);
    assert_eq!(answer.op, Op::Changes);
    assert!(!answer.ok, "{answer:?}");
    // E2 from b2 on, partial; E3 quiet, counted; E4; not E1.
    assert_eq!(listed(&answer), [(sha("b3"), true), (sha("d1"), false)]);
    let output = answer.result.as_ref().unwrap();
    assert_eq!(
        (output.from.as_str(), output.to.as_str()),
        (&*sha("b2"), &*sha("d1"))
    );
    assert_eq!(output.quiet, 1);
    // Only the PRs of the commits past the pin: b3, a release, has none.
    assert_eq!(output.entries[0].prs, [0_u32; 0]);
    let found = &output.entries[0].migrations[0].found;
    assert_eq!(
        found,
        &[CallSite {
            file: "src/lib.rs".to_owned(),
            line: 3,
            column: 18,
            text: "fn t() { let t = Timer::new(60); }".to_owned(),
        }]
    );
    assert_eq!(
        answer.limits,
        ["the API's lines carry no call sites: the compiler finds those once the pin moves"]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_release_starts_after_its_tag_a_path_names_from_and_an_older_sha_hears_everything() {
    let release = "registry+https://github.com/rust-lang/crates.io-index";
    let dir = game("release", Some(release));
    let answer = run(&dir, None);
    // v0.2.0 is b3, E2's last commit: E2 is in the engine already.
    assert_eq!(listed(&answer), [(sha("d1"), false)]);
    assert_eq!(answer.result.as_ref().unwrap().quiet, 1);
    fs::remove_dir_all(&dir).unwrap();

    let dir = game("path", None);
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(
        answer.error.as_deref().unwrap().contains("--from"),
        "{answer:?}"
    );
    assert!(answer.help.as_deref().unwrap().contains("--from"));

    // `--from` a sha older than the feed: every entry, and the limit.
    let answer = run(&dir, Some("0123456789abcdef"));
    assert_eq!(
        listed(&answer),
        [(sha("b3"), false), (sha("d1"), false)],
        "{answer:?}"
    );
    assert_eq!(answer.result.as_ref().unwrap().quiet, 2);
    assert!(
        answer.limits[0].starts_with(
            "your engine (0123456789ab) is older than the feed, which starts at a1a1a1a1a1a1 \
             (0.1.0); the changelog says what came before"
        ),
        "{:?}",
        answer.limits
    );
    // A release that is in no entry is an error; so is a shape of neither.
    let answer = run(&dir, Some("0.9.0"));
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.error.unwrap().contains("v0.9.0: no commit"));
    assert_eq!(run(&dir, Some("main")).code.as_deref(), Some("SH0001"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_lock_and_two_pins_name_from_too() {
    let dir = scratch("no-lock");
    fs::write(dir.join("feed.json"), FIXTURE).unwrap();
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.error.unwrap().contains("no Cargo.lock"));
    // With --from, the folder's own files are searched.
    assert!(run(&dir, Some(&sha("d1"))).ok);
    let two = lock(&[
        ("shuyi", Some(&git(&sha("b2")))),
        ("shuyi-core", Some(&git(&sha("c3")))),
    ]);
    fs::write(dir.join("Cargo.lock"), two).unwrap();
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    assert!(answer.error.unwrap().contains("two pins"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn ok_is_a_pin_at_the_newest_and_not_a_behaviour_line_alone() {
    let dir = game("ok", Some(&git(&sha("d1"))));
    let answer = run(&dir, None);
    assert!(answer.ok, "{answer:?}");
    assert_eq!(answer.result.as_ref().unwrap().entries, []);
    assert!(text(answer.result.as_ref().unwrap()).contains("the game's engine is current"));
    let answer = run(&dir, Some(&sha("c3")));
    assert!(!answer.ok);
    assert_eq!(listed(&answer), [(sha("d1"), false)]);
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    // A migration with no call site in the game, on a quiet entry's
    // neighbour, is nothing to change.
    let mut feed = read_feed(FIXTURE, "fixture").unwrap();
    feed.entries[0].behavior.clear();
    feed.entries[0].migrations = feed.entries[2].migrations.clone();
    feed.entries[0].migrations[0].find = vec!["nowhere(1)".to_owned()];
    let answered = answer_of(&feed, &Rev::Sha(sha("c3")), None);
    assert!(answered.ok, "{answered:?}");
    fs::remove_dir_all(&dir).unwrap();
}

/// `answer` over `feed` with no game's files.
fn answer_of(feed: &Feed, from: &Rev, to: Option<&Rev>) -> Answer<ChangesOutput> {
    super::answer(feed, from, true, to, &[])
}

#[test]
fn to_ends_the_range_and_must_not_be_before_from() {
    let feed = read_feed(FIXTURE, "fixture").unwrap();
    let answer = answer_of(&feed, &Rev::Sha(sha("b1")), Some(&Rev::Sha(sha("c1"))));
    // E2 after b1 (partial), and E3 up to c1 (partial, quiet: counted).
    let output = answer.result.unwrap();
    assert_eq!(output.to, sha("c1"));
    assert_eq!(output.entries.len(), 1);
    assert!(output.entries[0].partial);
    assert_eq!(output.entries[0].prs, [11]);
    assert_eq!(output.quiet, 1);
    // Inside one entry.
    let one = answer_of(&feed, &Rev::Sha(sha("b1")), Some(&Rev::Sha(sha("b2"))));
    let output = one.result.unwrap();
    assert_eq!(
        (output.entries.len(), output.entries[0].prs.as_slice()),
        (1, &[11][..])
    );
    let back = answer_of(&feed, &Rev::Sha(sha("d1")), Some(&Rev::Sha(sha("b2"))));
    assert_eq!(back.code.as_deref(), Some("SH0001"));
    assert!(
        back.error
            .unwrap()
            .contains("older than the engine the game has")
    );
    let nowhere = answer_of(
        &feed,
        &Rev::Sha(sha("b1")),
        Some(&Rev::Sha("0123456".into())),
    );
    assert!(nowhere.error.unwrap().starts_with("--to 0123456"));
    // At the same commit: nothing.
    let same = answer_of(&feed, &Rev::Sha(sha("b2")), Some(&Rev::Sha(sha("b2"))));
    assert!(same.ok);
    assert_eq!(same.result.unwrap().quiet, 0);
}

/// A [`Fetch`] that answers `answer` and keeps the URLs asked.
struct Fake {
    answer: Result<String, String>,
    asked: RefCell<Vec<String>>,
}

impl Fetch for Fake {
    fn fetch(&self, url: &str) -> Result<String, String> {
        self.asked.borrow_mut().push(url.to_owned());
        self.answer.clone()
    }
}

#[test]
fn a_feed_is_fetched_from_the_site_or_a_url_and_its_failure_names_it() {
    let dir = game("fetch", Some(&git(&sha("d1"))));
    let fake = Fake {
        answer: Ok(FIXTURE.to_owned()),
        asked: RefCell::new(Vec::new()),
    };
    assert!(changes_with(&ChangesInput::default(), &dir, &fake).ok);
    let input = ChangesInput {
        feed: Some("http://localhost:8080/changes.json".to_owned()),
        ..ChangesInput::default()
    };
    assert!(changes_with(&input, &dir, &fake).ok);
    assert_eq!(
        *fake.asked.borrow(),
        [FEED_URL, "http://localhost:8080/changes.json"]
    );
    assert!(FEED_URL.starts_with(crate::contract::new::ENGINE_SITE));
    let down = Fake {
        answer: Err("Could not resolve host".to_owned()),
        asked: RefCell::new(Vec::new()),
    };
    let answer = changes_with(&ChangesInput::default(), &dir, &down);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    assert_eq!(
        answer.error.as_deref(),
        Some(format!("{FEED_URL}: Could not resolve host").as_str())
    );
    assert!(answer.help.unwrap().contains("--feed"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_feed_of_another_schema_says_to_update_the_tools() {
    let error = read_feed(
        &FIXTURE.replace("\"schema\": 1", "\"schema\": 2"),
        "feed.json",
    )
    .unwrap_err();
    assert!(
        error.starts_with("feed.json: the feed's schema is 2, and this shuyi reads 1: update"),
        "{error}"
    );
    let dir = game("schema", Some(&git(&sha("d1"))));
    fs::write(
        dir.join("feed.json"),
        FIXTURE.replace("\"schema\": 1", "\"schema\": 2"),
    )
    .unwrap();
    let answer = run(&dir, None);
    assert_eq!(answer.code.as_deref(), Some("SH3004"));
    assert!(
        read_feed("{}", "x")
            .unwrap_err()
            .starts_with("x: not a change feed")
    );
    assert!(read_feed("{\"schema\": 1}", "x").is_err());
    fs::write(
        dir.join("feed.json"),
        "{\"schema\": 1, \"repo\": \"r\", \"entries\": []}",
    )
    .unwrap();
    assert_eq!(
        run(&dir, None).error.as_deref(),
        Some("the feed holds no commit")
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_snapshot_feed_of_3455_reads_into_these_types_field_for_field() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../xtask/src/changes/snapshots/xtask__changes__tests__changes.json.snap");
    let snap = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    // insta's header, then the JSON.
    let json = snap.splitn(3, "---\n").nth(2).unwrap();
    let feed = read_feed(json, "the snapshot").unwrap();
    // What these types write again is what 3455 wrote: no field is lost.
    let original: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_value(&feed).unwrap(), original);
    assert_eq!(feed.entries.len(), 2);
    // And so is the fixture's.
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let read = read_feed(FIXTURE, "fixture").unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), fixture);
}

#[test]
fn the_walk_skips_target_dot_folders_and_a_nested_workspace() {
    let dir = game("walk", None);
    fs::write(
        dir.join("src/wide.rs"),
        "// é ✓\nlet é = Timer::new(60); Timer::new(60)\r\n",
    )
    .unwrap();
    fs::create_dir_all(dir.join("crates/game")).unwrap();
    fs::write(
        dir.join("crates/game/Cargo.toml"),
        "[package]\nname = \"g\"\n# Timer::new(60)\n",
    )
    .unwrap();
    let sources = walk::sources(&dir);
    let paths: Vec<&str> = sources.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "Cargo.toml",
            "crates/game/Cargo.toml",
            "src/lib.rs",
            "src/wide.rs"
        ]
    );
    let found = walk::call_sites("Timer::new(60)", &sources);
    let places: Vec<(&str, u32, u32)> = found
        .iter()
        .map(|s| (s.file.as_str(), s.line, s.column))
        .collect();
    // The column counts characters: `é` is one, though two bytes.
    assert_eq!(
        places,
        [
            ("crates/game/Cargo.toml", 3, 3),
            ("src/lib.rs", 3, 18),
            ("src/wide.rs", 2, 9),
            ("src/wide.rs", 2, 25),
        ]
    );
    assert_eq!(found[2].text, "let é = Timer::new(60); Timer::new(60)");
    assert_eq!(walk::call_sites("", &sources), []);
    assert!(walk::is_workspace(
        "[package]\n\n[workspace.dependencies]\n"
    ));
    assert!(!walk::is_workspace("[package]\nworkspace = \"..\"\n"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_text_is_markdown_with_the_range_the_diff_and_the_call_sites() {
    let dir = game("text", Some(&git(&sha("b2"))));
    let answer = run(&dir, None);
    let said = text(answer.result.as_ref().unwrap());
    insta::assert_snapshot!(said);
    // Through `to_text`, the limit follows.
    assert!(answer.to_text(text).ends_with(
        "limits:\n  - the API's lines carry no call sites: the compiler finds those once the pin \
         moves\n"
    ));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_cli_runs_it_with_no_project_and_its_exit_code_says_whether_its_current() {
    let dir = game("cli", Some(&git(&sha("b2"))));
    let args = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let code = |items: &[&str]| without_project("changes", &args(items), &dir, "shuyi");
    assert_eq!(code(&["--feed", "feed.json", "--json"]), Some(1));
    assert_eq!(code(&["--feed", "feed.json"]), Some(1));
    let newest = sha("d1");
    assert_eq!(
        code(&["--feed", "feed.json", "--from", &newest, "--json"]),
        Some(0)
    );
    assert_eq!(code(&["--feed", "missing.json"]), Some(1));
    assert_eq!(code(&["--feed"]), Some(2));
    assert_eq!(code(&["--from", "x", "--from", "y"]), Some(2));
    assert_eq!(code(&["--nope", "1"]), Some(2));
    assert_eq!(code(&["stray"]), Some(2));
    // A path pin is a wrong argument: no --from.
    fs::write(dir.join("Cargo.lock"), lock(&[("shuyi", None)])).unwrap();
    assert_eq!(code(&["--feed", "feed.json"]), Some(2));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn parse_args_reads_each_flag_once() {
    let args = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let input = parse_args(&args(&[
        "--to", "0.2.0", "--from", "abcdef1", "--feed", "f",
    ]))
    .unwrap();
    assert_eq!(input.from.as_deref(), Some("abcdef1"));
    assert_eq!(input.to.as_deref(), Some("0.2.0"));
    assert_eq!(input.feed.as_deref(), Some("f"));
    assert_eq!(parse_args(&[]).unwrap(), ChangesInput::default());
    assert_eq!(
        parse_args(&args(&["--to"])).unwrap_err(),
        "--to takes a value"
    );
    assert!(usage("cargo shuyi").starts_with("usage: cargo shuyi changes [--from"));
}
