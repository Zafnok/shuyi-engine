use super::*;

const BASE: &str = "https://example.org/shuyi/";

fn lines(list: &[&str]) -> Vec<String> {
    list.iter().map(|l| (*l).to_owned()).collect()
}

fn crates(list: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    list.iter()
        .map(|(name, l)| ((*name).to_owned(), lines(l)))
        .collect()
}

/// A sha of 40 characters made of `c`.
fn sha(c: char) -> String {
    std::iter::repeat_n(c, 40).collect()
}

/// The fake history, newest first as `git log` writes it: a ticket with a
/// `Breaking:` line and a migration block, one with a `Behaviour:` line, a
/// sonar PR and the `v0.2.0` release.
fn history() -> String {
    [
        format!(
            "{}\t2026-11-28T12:00:00+00:00\tHEAD -> main, tag: v0.2.0, origin/main\tRelease 0.2.0 (#14)",
            sha('d')
        ),
        format!(
            "{}\t2026-11-27T12:00:00+00:00\t\tsonar(shuyi-core): three smells (#13)",
            sha('c')
        ),
        format!(
            "{}\t2026-11-26T12:00:00+00:00\t\t[2002] A label reads better (#12)",
            sha('b')
        ),
        format!(
            "{}\t2026-11-25T12:00:00+00:00\t\t[2001] A timer takes a Step (#11)",
            sha('a')
        ),
    ]
    .join("\n")
        + "\n"
}

const BREAKING_TICKET: &str = "---
id: \"2001\"
title: \"A timer takes a Step\"
---

# 2001

## Scope

Breaking: shuyi-core: not this one, it is not in the notes

## Completion notes

Done.

- Breaking: shuyi-core, shuyi-ui: `Timer::new`: takes a `Step` instead of a `u32`

  ```migration
  since: 0.2.0
  what: A timer takes its step as a Step, not a number.
  old: Timer::new(u32)
  new: Timer::new(Step)
  before: |
    let t = Timer::new(60);
  after: |
    let t = Timer::new(Step::from_ticks(60));
  find: [\"Timer::new(60)\"]
  ```

Breaking: none, the rest is new
";

const BEHAVIOUR_TICKET: &str = "---
id: \"2002\"
---

## Completion notes

Behaviour: shuyi-ui: the pause label reads `Paused` <not `PAUSE`> & stays \"on\"
";

fn done() -> Vec<(String, String)> {
    vec![
        ("2001-a-timer.md".to_owned(), BREAKING_TICKET.to_owned()),
        ("2002-a-label.md".to_owned(), BEHAVIOUR_TICKET.to_owned()),
        (
            "2003-other.md".to_owned(),
            "## Completion notes\n\nBehaviour: shuyi-app: never read\n".to_owned(),
        ),
    ]
}

fn before() -> BTreeMap<String, Vec<String>> {
    crates(&[
        (
            "shuyi-core",
            &[
                "pub mod shuyi_core::timer",
                "pub fn shuyi_core::timer::Timer::new(step: u32) -> Self",
                "pub fn shuyi_core::timer::Timer::left(&self) -> u32",
                "pub fn shuyi_core::timer::Timer::reset(&mut self)",
                "impl core::clone::Clone for shuyi_core::timer::Timer",
            ],
        ),
        ("shuyi-gone", &["pub fn shuyi_gone::f()"]),
    ])
}

fn after() -> BTreeMap<String, Vec<String>> {
    crates(&[
        (
            "shuyi-core",
            &[
                "pub mod shuyi_core::timer",
                "pub fn shuyi_core::timer::Timer::new(step: shuyi_core::Step) -> Self",
                "pub fn shuyi_core::timer::Timer::left(&self) -> u32",
                "impl core::clone::Clone for shuyi_core::timer::Timer",
                "impl core::fmt::Debug for shuyi_core::timer::Timer",
            ],
        ),
        ("shuyi-new", &["pub mod shuyi_new", "pub fn shuyi_new::g()"]),
    ])
}

/// A `git` that answers `args` with `log` alone.
fn fake_git(want: Vec<String>, log: String) -> impl Fn(&[&str]) -> Result<String, String> {
    move |args: &[&str]| {
        assert_eq!(args, want.iter().map(String::as_str).collect::<Vec<_>>());
        Ok(log.clone())
    }
}

fn range_git(from: &str, to: &str, log: String) -> impl Fn(&[&str]) -> Result<String, String> {
    fake_git(
        lines(&[
            "log",
            "--first-parent",
            LOG_FORMAT,
            &format!("{from}..{to}"),
        ]),
        log,
    )
}

/// The entry of the fake history over the fake listings.
fn entry() -> Entry {
    let previous = Listings {
        commit: sha('0'),
        crates: before(),
    };
    let after = after();
    let done = done();
    let to = sha('d');
    let inputs = Inputs {
        previous: Some(&previous),
        listings: &after,
        commit: &to,
        version: "0.2.0",
        done: &done,
    };
    build(&inputs, &range_git(&sha('0'), &to, history()))
        .unwrap()
        .unwrap()
}

#[test]
fn an_entry_holds_the_four_commits_oldest_first() {
    let entry = entry();
    assert_eq!(entry.from, Some(sha('0')));
    assert_eq!(entry.to, sha('d'));
    assert_eq!(entry.version, "0.2.0");
    let read: Vec<_> = entry
        .commits
        .iter()
        .map(|c| (c.sha.clone(), c.pr, c.ticket.as_deref(), c.tag.as_deref()))
        .collect();
    assert_eq!(
        read,
        [
            (sha('a'), Some(11), Some("2001"), None),
            (sha('b'), Some(12), Some("2002"), None),
            (sha('c'), Some(13), None, None),
            (sha('d'), Some(14), None, Some("v0.2.0")),
        ]
    );
    assert_eq!(entry.commits[0].date, "2026-11-25T12:00:00+00:00");
    assert_eq!(
        entry.commits[2].subject,
        "sonar(shuyi-core): three smells (#13)"
    );
    assert!(!entry.quiet);
    assert_eq!(entry.note, None);
}

#[test]
fn an_entry_holds_exactly_the_two_tickets_lines_and_block() {
    let entry = entry();
    assert_eq!(
        entry.breaking,
        [Line {
            ticket: "2001".to_owned(),
            crates: lines(&["shuyi-core", "shuyi-ui"]),
            text: "`Timer::new`: takes a `Step` instead of a `u32`".to_owned(),
        }]
    );
    assert_eq!(
        entry.behaviour,
        [Line {
            ticket: "2002".to_owned(),
            crates: lines(&["shuyi-ui"]),
            text: "the pause label reads `Paused` <not `PAUSE`> & stays \"on\"".to_owned(),
        }]
    );
    assert_eq!(entry.migrations.len(), 1);
    let m = &entry.migrations[0];
    assert_eq!(m.ticket, "2001");
    assert_eq!(m.since, "0.2.0");
    assert_eq!(m.before, "let t = Timer::new(60);\n");
    assert_eq!(m.find, ["Timer::new(60)"]);
}

#[test]
fn the_log_is_read_for_its_pr_ticket_and_tag() {
    let commits = parse_log(&history()).unwrap();
    assert_eq!(commits.len(), 4);
    assert_eq!(commits[3].tag.as_deref(), Some("v0.2.0"));
    // A tag that isn't a release's is no tag; a subject with no number has
    // no PR.
    let log = format!("{}\t2026-11-28T00:00:00Z\ttag: nightly\tA push\n", sha('e'));
    let one = &parse_log(&log).unwrap()[0];
    assert_eq!(
        (one.pr, one.ticket.as_deref(), one.tag.as_deref()),
        (None, None, None)
    );
    assert!(parse_log("one\ttwo\n").is_err());
}

#[test]
fn an_items_path_is_its_lines() {
    let path = |line: &str| item_path(line);
    assert_eq!(
        path("pub fn shuyi_core::rng::Rng::next(&mut self) -> u64").as_deref(),
        Some("shuyi_core::rng::Rng::next")
    );
    assert_eq!(
        path("pub fn shuyi_core::seed() -> u64").as_deref(),
        Some("shuyi_core::seed")
    );
    assert_eq!(
        path("pub struct shuyi_core::grid::Grid<T>").as_deref(),
        Some("shuyi_core::grid::Grid")
    );
    // A method of a generic type keeps its own path.
    assert_eq!(
        path("pub fn shuyi_core::grid::Grid<T>::get(&self, at: usize) -> Option<&T>").as_deref(),
        Some("shuyi_core::grid::Grid::get")
    );
    assert_eq!(
        path("pub const shuyi_core::MAX: u32").as_deref(),
        Some("shuyi_core::MAX")
    );
    assert_eq!(
        path("pub shuyi_core::Point::x: i32").as_deref(),
        Some("shuyi_core::Point::x")
    );
    assert_eq!(
        path("impl core::clone::Clone for shuyi_core::grid::Grid"),
        None
    );
}

#[test]
fn a_changed_signature_is_one_changed_and_the_rest_removed_or_added() {
    let api = entry().api;
    let names: Vec<&str> = api.iter().map(|k| k.krate.as_str()).collect();
    assert_eq!(names, ["shuyi-core", "shuyi-gone", "shuyi-new"]);
    let core = &api[0];
    assert_eq!(
        core.changed,
        [Changed {
            path: "shuyi_core::timer::Timer::new".to_owned(),
            old: "pub fn shuyi_core::timer::Timer::new(step: u32) -> Self".to_owned(),
            new: "pub fn shuyi_core::timer::Timer::new(step: shuyi_core::Step) -> Self".to_owned(),
        }]
    );
    assert_eq!(
        core.removed,
        ["pub fn shuyi_core::timer::Timer::reset(&mut self)"]
    );
    assert_eq!(
        core.added,
        ["impl core::fmt::Debug for shuyi_core::timer::Timer"]
    );
    // A crate gone is all removed, a new crate all added.
    assert_eq!(api[1].removed, ["pub fn shuyi_gone::f()"]);
    assert!(api[1].added.is_empty() && api[1].changed.is_empty());
    assert_eq!(api[2].added, ["pub mod shuyi_new", "pub fn shuyi_new::g()"]);
    assert!(api[2].removed.is_empty() && api[2].changed.is_empty());
}

#[test]
fn a_path_removed_or_added_twice_is_not_paired() {
    let from = lines(&[
        "pub fn shuyi_core::Id::from(n: u8) -> Self",
        "pub fn shuyi_core::Id::from(n: u16) -> Self",
    ]);
    let to = lines(&["pub fn shuyi_core::Id::from(n: u32) -> Self"]);
    let change = diff_crate("shuyi-core", &from, &to).unwrap();
    assert_eq!(change.changed, []);
    assert_eq!(change.removed, from);
    assert_eq!(change.added, to);
    // Added twice, the same.
    let change = diff_crate("shuyi-core", &to, &from).unwrap();
    assert_eq!(change.changed, []);
    // A line there twice and then once is removed once.
    let twice = lines(&["impl X for shuyi_core::A", "impl X for shuyi_core::A"]);
    let change = diff_crate("shuyi-core", &twice, &twice[..1]).unwrap();
    assert_eq!(change.removed, twice[..1]);
    assert_eq!(diff_crate("shuyi-core", &twice, &twice), None);
}

#[test]
fn a_lines_crates_are_before_its_second_colon() {
    let line = read_line(
        "2001",
        "Breaking: shuyi-core,  shuyi-ui : `a::b`: c",
        "Breaking:",
    )
    .unwrap();
    assert_eq!(line.crates, ["shuyi-core", "shuyi-ui"]);
    assert_eq!(line.text, "`a::b`: c");
    let line = read_line("2001", "Behaviour: no crates named", "Behaviour:").unwrap();
    assert_eq!(line.crates, [] as [String; 0]);
    assert_eq!(line.text, "no crates named");
    assert_eq!(read_line("2001", "Breaking: none.", "Breaking:"), None);
    assert_eq!(
        read_line("2001", "Breaking: None, it is new", "Breaking:"),
        None
    );
    // A crate whose name starts with `none` is a crate.
    assert!(read_line("2001", "Breaking: nonesuch: x", "Breaking:").is_some());
}

#[test]
fn the_first_entry_has_no_from_no_api_and_the_note() {
    let listings = after();
    let done = done();
    let to = sha('d');
    let inputs = Inputs {
        previous: None,
        listings: &listings,
        commit: &to,
        version: "0.2.0",
        done: &done,
    };
    let log = history().lines().next().unwrap().to_owned();
    let git = fake_git(lines(&["log", "-1", LOG_FORMAT, &to]), log);
    let entry = build(&inputs, &git).unwrap().unwrap();
    assert_eq!(entry.from, None);
    assert_eq!(entry.commits.len(), 1);
    assert_eq!(entry.api, []);
    assert!(entry.quiet);
    assert_eq!(entry.note.as_deref(), Some(FIRST_NOTE));
    let json = serde_json::to_value(&entry).unwrap();
    assert_eq!(json["from"], serde_json::Value::Null);
    assert_eq!(json["note"], FIRST_NOTE);
}

#[test]
fn a_build_at_the_last_commit_makes_no_entry() {
    let previous = Listings {
        commit: sha('d'),
        crates: after(),
    };
    let listings = after();
    let to = sha('d');
    let inputs = Inputs {
        previous: Some(&previous),
        listings: &listings,
        commit: &to,
        version: "0.2.0",
        done: &[],
    };
    let git = |_: &[&str]| -> Result<String, String> { panic!("no git call") };
    assert_eq!(build(&inputs, &git).unwrap(), None);
}

#[test]
fn the_fields_of_an_entry_are_in_the_tickets_order() {
    let json = serde_json::to_string(&entry()).unwrap();
    let at = |key: &str| json.find(&format!("\"{key}\":")).unwrap();
    let keys = [
        "from",
        "to",
        "version",
        "commits",
        "api",
        "breaking",
        "behaviour",
        "migrations",
        "quiet",
    ];
    assert!(keys.windows(2).all(|w| at(w[0]) < at(w[1])), "{json}");
    assert!(!json.contains("\"note\""));
    let back: Entry = serde_json::from_str(&json).unwrap();
    assert_eq!(back, entry());
}

/// The sha of the `n`th fake build: its first 12 characters are `n`.
fn nth(n: usize) -> String {
    format!("{n:012}{:028}", 0)
}

/// A quiet entry of `n`, from the sha of `n - 1`.
fn quiet(n: usize) -> Entry {
    let at = nth;
    Entry {
        from: Some(at(n - 1)),
        to: at(n),
        version: "0.1.0".to_owned(),
        commits: vec![Commit {
            sha: at(n),
            date: "2026-11-28T00:00:00Z".to_owned(),
            subject: format!("Commit {n}"),
            pr: None,
            ticket: None,
            tag: None,
        }],
        api: Vec::new(),
        breaking: Vec::new(),
        behaviour: Vec::new(),
        migrations: Vec::new(),
        quiet: true,
        note: None,
    }
}

#[test]
fn a_quiet_entry_is_a_line() {
    let quiet = quiet(7);
    let text = index(std::slice::from_ref(&quiet), BASE, INDEX_BUDGET_BYTES);
    assert!(
        text.contains(
            "- `000000000006..000000000007`, 0.1.0: nothing a game sees; commits `000000000007`."
        ),
        "{text}"
    );
    assert!(!text.contains("## `"));
}

#[test]
fn index_md_keeps_the_newest_entries_under_its_budget() {
    let mut entries: Vec<Entry> = (1..=500).rev().map(quiet).collect();
    // Some carry an API change, so a section is cut too.
    for (n, entry) in entries.iter_mut().enumerate().filter(|(n, _)| n % 3 == 0) {
        entry.quiet = false;
        entry.api = vec![CrateChange {
            krate: "shuyi-core".to_owned(),
            removed: Vec::new(),
            added: (0..20)
                .map(|i| format!("pub fn shuyi_core::item_{n}_{i}(a: u32, b: u32) -> u32"))
                .collect(),
            changed: Vec::new(),
        }];
    }
    let text = index(&entries, BASE, INDEX_BUDGET_BYTES);
    assert!(text.len() <= INDEX_BUDGET_BYTES, "{}", text.len());
    // The newest is in, and the oldest out.
    assert!(text.contains("`000000000500`"));
    assert!(text.contains("pub fn shuyi_core::item_0_0"));
    assert!(!text.contains("Commit 1."));
    let last = text.trim_end().lines().last().unwrap();
    assert!(last.starts_with("Older entries, from `"), "{last}");
    assert!(last.contains(&format!("({BASE}changes/changes.json)")));

    // Whole, it says so, and names changes.json still.
    let text = index(&entries[..3], BASE, INDEX_BUDGET_BYTES);
    let last = text.trim_end().lines().last().unwrap();
    assert!(
        last.starts_with("That is every entry; [changes.json]"),
        "{last}"
    );
}

#[test]
fn options_parse() {
    let args = lines(&[
        "--previous",
        "p",
        "--listings",
        "l",
        "--out",
        "o",
        "--base-url",
        "https://x.org/s",
        "--commit",
        "abc",
    ]);
    let options = Options::parse(&args).unwrap();
    assert_eq!(options.base_url, "https://x.org/s/");
    assert_eq!(options.previous, PathBuf::from("p"));
    assert_eq!(options.commit, "abc");
    assert_eq!(Options::parse(&args[..8]), None);
    assert_eq!(Options::parse(&args[..9]), None);
    let mut twice = args.clone();
    twice.extend(lines(&["--out", "x"]));
    assert_eq!(Options::parse(&twice), None);
    let mut unknown = args;
    unknown.extend(lines(&["--site", "x"]));
    assert_eq!(Options::parse(&unknown), None);
}

/// A checkout with the fake tickets, and the folders `run` reads.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("xtask-changes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let folder = root.join("tickets/done");
        fs::create_dir_all(&folder).unwrap();
        for (file, text) in done() {
            fs::write(folder.join(file), text).unwrap();
        }
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"0.2.0\"\n",
        )
        .unwrap();
        for dir in ["previous", "listings"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        for (name, l) in after() {
            fs::write(
                root.join("listings").join(format!("{name}.txt")),
                api_text::plain(&l),
            )
            .unwrap();
        }
        Self { root }
    }

    fn options(&self) -> Options {
        Options {
            previous: self.root.join("previous"),
            listings: self.root.join("listings"),
            out: self.root.join("out"),
            base_url: BASE.to_owned(),
            commit: sha('d'),
        }
    }

    fn previous(&self, name: &str, text: &str) {
        fs::write(self.root.join("previous").join(name), text).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

use crate::api_text;

/// The previous build's `listing.json`.
fn previous_listing() -> String {
    serde_json::to_string_pretty(&Listings {
        commit: sha('0'),
        crates: before(),
    })
    .unwrap()
}

/// A previous `changes.json` of one entry, written by hand with its own
/// spacing and an order of keys of its own, to be kept as it is.
const PREVIOUS_FEED: &str = r#"{
  "schema": 1,
  "repo": "https://github.com/Zafnok/shuyi-engine",
  "entries": [
    {"from": null, "to": "0000000000000000000000000000000000000000", "version": "0.1.0",
     "commits": [{"sha": "0000000000000000000000000000000000000000", "date": "2026-11-20T00:00:00Z",
       "subject": "[2000] Start", "pr": 10, "ticket": "2000", "tag": null}],
     "api": [], "breaking": [], "behaviour": [], "migrations": [], "quiet": true,
     "note": "The feed starts here: earlier changes are in the changelog"}
  ]
}"#;

#[test]
fn the_fake_history_through_the_command() {
    let fixture = Fixture::new("snapshot");
    fixture.previous("listing.json", &previous_listing());
    fixture.previous("changes.json", PREVIOUS_FEED);
    let options = fixture.options();
    let written = run(
        &fixture.root,
        &options,
        &range_git(&sha('0'), &sha('d'), history()),
    )
    .unwrap();
    write(&options.out, &written).unwrap();
    for name in ["changes.json", "listing.json", "index.md"] {
        let text = fs::read_to_string(options.out.join(name)).unwrap();
        insta::assert_snapshot!(name, text);
    }
    assert_eq!(
        written.note,
        format!(
            "changes: 2 entries; the new one, {}..{}, has 4 commits",
            &sha('0')[..12],
            &sha('d')[..12]
        )
    );
}

#[test]
fn the_previous_entries_follow_the_new_one_unchanged() {
    let fixture = Fixture::new("kept");
    fixture.previous("listing.json", &previous_listing());
    fixture.previous("changes.json", PREVIOUS_FEED);
    let written = run(
        &fixture.root,
        &fixture.options(),
        &range_git(&sha('0'), &sha('d'), history()),
    )
    .unwrap();
    let feed = &written.files[0].1;
    let old =
        &PREVIOUS_FEED[PREVIOUS_FEED.find("{\"from\"").unwrap()..PREVIOUS_FEED.rfind('}').unwrap()];
    let old = &old[..=old.rfind('}').unwrap()];
    assert!(feed.contains(old), "{feed}");
    let value: serde_json::Value = serde_json::from_str(feed).unwrap();
    assert_eq!(value["schema"], 1);
    assert_eq!(value["repo"], REPO_URL);
    let entries = value["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["to"], sha('d'));
    assert_eq!(entries[1]["note"], FIRST_NOTE);
    // The new listing names the new commit, for the next build.
    let listing: Listings = serde_json::from_str(&written.files[1].1).unwrap();
    assert_eq!(listing.commit, sha('d'));
    assert_eq!(listing.crates, after());
}

#[test]
fn with_no_previous_files_the_feed_starts() {
    let fixture = Fixture::new("first");
    let log = history().lines().next().unwrap().to_owned();
    let git = fake_git(lines(&["log", "-1", LOG_FORMAT, &sha('d')]), log);
    let written = run(&fixture.root, &fixture.options(), &git).unwrap();
    let value: serde_json::Value = serde_json::from_str(&written.files[0].1).unwrap();
    let entries = value["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["from"], serde_json::Value::Null);
    assert_eq!(entries[0]["api"], serde_json::json!([]));
    assert_eq!(entries[0]["note"], FIRST_NOTE);
}

#[test]
fn a_previous_feed_of_another_schema_fails() {
    let fixture = Fixture::new("schema");
    fixture.previous(
        "changes.json",
        r#"{"schema": 2, "repo": "x", "entries": []}"#,
    );
    let git = |_: &[&str]| -> Result<String, String> { panic!("no git call") };
    let error = run(&fixture.root, &fixture.options(), &git).err().unwrap();
    assert!(error.contains("its schema is 2"), "{error}");
}

#[test]
fn listings_are_read_a_crate_a_file() {
    let fixture = Fixture::new("listings");
    fs::write(fixture.root.join("listings/notes.md"), "not a listing").unwrap();
    assert_eq!(
        read_listings(&fixture.root.join("listings")).unwrap(),
        after()
    );
    assert!(read_listings(&fixture.root.join("previous")).is_err());
}
