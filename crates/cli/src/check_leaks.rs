//! `check-leaks`: a game's public repository never quotes the private
//! files it builds with, and no CI job that checks them out keeps a build
//! of them in a cache or an artifact (the `shuyi-private-files` skill, §6).
//! It runs on a project whose `shuyi.ron` has `private_assets`, with its
//! rules in `private_assets.leaks` ([`Leaks`]).
//!
//! **Quotes.** The lines and rows are read from the private checkout: every
//! `.dlg` script and `.map` map under its folders (`private_assets.folders`),
//! through the engine's readers ([`parse_dlg`], [`grid_map::header_lines`]).
//! Each tracked file (`git ls-files`) is then searched for
//!
//! - any run of [`Leaks::phrase`] words of a line (a caption, a speech, a
//!   narration or a reply), as words: case, punctuation and line breaks
//!   aside, so a line wrapped in a text box of a snapshot is found;
//! - a whole line shorter than that, of at least [`Leaks::short`] words, as
//!   it is written;
//! - a whole row of a map (its grid, after `---`) of at least [`Leaks::row`]
//!   characters and three kinds of tile.
//!
//! A token (`{n:keeper}`) splits a line: its parts are searched apart, as
//! the screen fills the token in. The paths under [`Leaks::unsearched`]
//! (the tickets) are not searched, but a `README.md` is wherever it is.
//! What is found is named by place only, the file and line of the quote and
//! of its source: the output never quotes the line itself, as CI's logs are
//! public.
//!
//! **Workflows.** A job of `.github/workflows/*.yml` with a step that uses
//! the private files' action ([`Leaks::action`]) builds with them, so its
//! builds embed them, and a fork's pull request can restore its base
//! branch's caches and download any artifact. Such a job fails when a step
//!
//! - caches `target/` with `Swatinem/rust-cache`, unless `cache-targets` is
//!   `false` or `save-if` is `false` (a restore-only cache saves nothing,
//!   and restores what a job without the private files saved);
//! - caches a `target` folder with another cache step (`actions/cache`,
//!   `actions/cache/save`; `actions/cache/restore` saves nothing);
//! - uploads an artifact (`actions/upload-artifact`,
//!   `actions/upload-pages-artifact`) that [`Leaks::uploads`] doesn't
//!   allow, by its `name:` or one of its `path:` lines.
//!
//! `false` is the literal, or the template's guard `${{
//! hashFiles('<the action>/action.yml') == '' }}`, which is false wherever
//! the action is; an `if:` that holds that guard (with `&&`, never `||`)
//! never runs the step. Any other expression may be true, so it fails, as
//! do `cache-workspace-crates: "false"` and `cache-all-crates: "false"`,
//! which still save `target/` and lean on rust-cache's cleaning, which
//! misses folders such as `target/doc/`. Each problem names the
//! workflow, the job, and the step's number and name.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_norway::Value;
use shuyi_assets::dialogue::{Directive, Lines, Parsed, Step, parse_dlg};
use shuyi_assets::grid_map;

use crate::project::{Leaks, PrivateAssets};

/// The folder of the workflows, from the project's root.
pub const WORKFLOWS: &str = ".github/workflows";

/// Every directive a game may add, read as one that shows no text: the
/// check needs only the engine's own steps.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AnyDirective;

impl Directive for AnyDirective {
    fn parse(_name: &str, _args: &str) -> Option<Parsed<Self>> {
        Some(Parsed::step(Self))
    }

    fn print(&self) -> String {
        String::new()
    }
}

/// The private lines and map rows, each with the place it comes from
/// (`private/files/dialogue/ch01.dlg:72`), and the rules they are looked
/// for by. Build it with [`Sources::new`] or [`Sources::read`] (ADR-0039).
#[derive(Debug)]
#[non_exhaustive]
pub struct Sources {
    /// [`Leaks::phrase`], [`Leaks::short`] and [`Leaks::row`].
    phrase: usize,
    short: usize,
    row: usize,
    /// Every run of `phrase` words of a line.
    phrases: BTreeMap<Vec<String>, String>,
    /// Every line (or part of one between tokens) of `short` words or more
    /// but fewer than `phrase`, as written.
    shorts: BTreeMap<String, String>,
    /// Every map row looked for.
    rows: BTreeMap<String, String>,
}

impl Sources {
    /// No source yet, looked for by `rules`.
    pub fn new(rules: &Leaks) -> Self {
        Self {
            phrase: rules.phrase.max(1),
            short: rules.short.max(1),
            row: rules.row.max(1),
            phrases: BTreeMap::new(),
            shorts: BTreeMap::new(),
            rows: BTreeMap::new(),
        }
    }

    /// Reads every `.dlg` and `.map` file under the folders of the private
    /// checkout in `root`, at any depth. A folder that isn't there (no
    /// checkout) adds nothing.
    pub fn read(root: &Path, private: &PrivateAssets) -> Result<Self, String> {
        let mut sources = Self::new(&private.leaks);
        let mut files = Vec::new();
        for folder in &private.folders {
            let shown = format!("{}/{folder}", private.checkout);
            files_under(
                &root.join(&private.checkout).join(folder),
                &shown,
                &mut files,
            )?;
        }
        files.sort();
        for (shown, path) in files {
            if !has_extension(&shown, &["dlg", "map"]) {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(|e| format!("can't read {shown}: {e}"))?;
            if has_extension(&shown, &["dlg"]) {
                sources.add_script(&shown, &text);
            } else {
                sources.add_map(&shown, &text);
            }
        }
        Ok(sources)
    }

    /// Adds the lines of the script `text`, shown as `shown`.
    pub fn add_script(&mut self, shown: &str, text: &str) {
        let (scenes, _) = parse_dlg::<AnyDirective>(shown, text);
        let mut said = Vec::new();
        for scene in &scenes {
            said_in(&scene.scene.steps, &scene.lines, &mut said);
        }
        for (line, text) in said {
            let from = format!("{shown}:{line}");
            for part in parts(text) {
                let words = words(part);
                if words.len() >= self.phrase {
                    for run in words.windows(self.phrase) {
                        self.phrases
                            .entry(run.to_vec())
                            .or_insert_with(|| from.clone());
                    }
                } else if words.len() >= self.short {
                    self.shorts
                        .entry(part.trim().to_owned())
                        .or_insert_with(|| from.clone());
                }
            }
        }
    }

    /// Adds the rows of the map `text`, shown as `shown`: the lines after
    /// its header and `---`.
    pub fn add_map(&mut self, shown: &str, text: &str) {
        let header = grid_map::header_lines(text).len();
        for (index, line) in text.lines().enumerate().skip(header + 1) {
            let row = line.trim_end();
            let kinds: BTreeSet<char> = row.chars().collect();
            if row.chars().count() >= self.row && kinds.len() >= 3 {
                self.rows
                    .entry(row.to_owned())
                    .or_insert_with(|| format!("{shown}:{}", index + 1));
            }
        }
    }

    /// Whether there is nothing to look for.
    pub fn is_empty(&self) -> bool {
        self.phrases.is_empty() && self.shorts.is_empty() && self.rows.is_empty()
    }

    /// Where `text` quotes a line or a map row: each source once, with the
    /// line of `text` (from 1) its first quote starts on, in order.
    pub fn find<'a>(&'a self, text: &str) -> Vec<(usize, String)> {
        let mut first: BTreeMap<&str, usize> = BTreeMap::new();
        let mut quoted = |from: &'a str, line: usize| {
            let at = first.entry(from).or_insert(line);
            *at = (*at).min(line);
        };
        let tokens = numbered_words(text);
        for run in tokens.windows(self.phrase) {
            let words: Vec<String> = run.iter().map(|(_, w)| w.clone()).collect();
            if let Some(from) = self.phrases.get(&words) {
                quoted(from, run[0].0);
            }
        }
        for (index, line) in text.lines().enumerate() {
            let whole = self.shorts.iter().chain(&self.rows);
            for (_, from) in whole.filter(|(said, _)| line.contains(said.as_str())) {
                quoted(from, index + 1);
            }
        }
        let mut found: Vec<(usize, String)> = first
            .into_iter()
            .map(|(from, line)| (line, from.to_owned()))
            .collect();
        found.sort();
        found
    }
}

/// Each line of `steps` that puts text on screen, with the line of the file
/// it starts on: a caption, a speech, a narration, a reply, and those in a
/// reply's reaction or an `@if` block.
fn said_in<'a, D>(steps: &'a [Step<D>], lines: &Lines, out: &mut Vec<(u32, &'a str)>) {
    let mut blocks = lines.blocks.iter();
    for (index, step) in steps.iter().enumerate() {
        let line = lines.steps.get(index).copied().unwrap_or_default();
        match step {
            Step::Caption { text } | Step::Say { text, .. } | Step::Narrate { text, .. } => {
                out.push((line, text));
            }
            Step::Choice { options } => {
                let parts = blocks.next().map_or(&[][..], Vec::as_slice);
                for (number, option) in options.iter().enumerate() {
                    let part = parts.get(number);
                    out.push((part.map_or(line, |part| part.line), &option.text));
                    let empty = Lines::default();
                    let lines = part.map_or(&empty, |part| &part.lines);
                    said_in(&option.steps, lines, out);
                }
            }
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => {
                let parts = blocks.next().map_or(&[][..], Vec::as_slice);
                let empty = Lines::default();
                let lines = |number: usize| parts.get(number).map_or(&empty, |part| &part.lines);
                said_in(then, lines(0), out);
                said_in(otherwise, lines(1), out);
            }
            // Nothing said: a portrait, the music, a game's line, a
            // variable set, and steps of later formats.
            _ => {}
        }
    }
}

/// The parts of `said` between its tokens (`{n:keeper}`, `{lead|the exile}`).
fn parts(said: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = said;
    while let Some(open) = rest.find('{') {
        parts.push(&rest[..open]);
        rest = rest[open..].split_once('}').map_or("", |(_, after)| after);
    }
    parts.push(rest);
    parts
}

/// The words of `text`: lowercase runs of letters, digits and apostrophes,
/// without an apostrophe at either end.
fn words(text: &str) -> Vec<String> {
    numbered_words(text).into_iter().map(|(_, w)| w).collect()
}

/// [`words`], each with the line of `text` it is on (from 1).
fn numbered_words(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.replace('\u{2019}', "'").to_lowercase();
        let runs = line.split(|c: char| !(c.is_alphanumeric() || c == '\''));
        for word in runs.map(|w| w.trim_matches('\'')).filter(|w| !w.is_empty()) {
            out.push((index + 1, word.to_owned()));
        }
    }
    out
}

/// Each file under `dir` at any depth, shown as `shown/…`, into `out`; a
/// folder that isn't there adds none.
fn files_under(
    dir: &Path,
    shown: &str,
    out: &mut Vec<(String, std::path::PathBuf)>,
) -> Result<(), String> {
    if !dir.is_dir() {
        return Ok(());
    }
    let entries = fs::read_dir(dir).map_err(|e| format!("can't read {shown}: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("can't read {shown}: {e}"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|e| format!("can't read {shown}/{name}: {e}"))?;
        if kind.is_dir() {
            files_under(&path, &format!("{shown}/{name}"), out)?;
        } else if kind.is_file() {
            out.push((format!("{shown}/{name}"), path));
        }
    }
    Ok(())
}

/// Whether the file `name` ends in one of the extensions `extensions`,
/// in any case.
fn has_extension(name: &str, extensions: &[&str]) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ext| extensions.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

/// Whether the tracked file `path` is searched: not under one of
/// `unsearched` nor in the checkout, but a `README.md` is.
pub fn searched(path: &str, rules: &Leaks, checkout: &str) -> bool {
    let in_checkout = path.starts_with(&format!("{checkout}/"));
    !in_checkout
        && (path.rsplit('/').next() == Some("README.md")
            || !rules
                .unsearched
                .iter()
                .any(|prefix| path.starts_with(prefix)))
}

/// Each quote in the files `tracked` of `root` of what `sources` holds, as
/// `path:line quotes source`, in order. A file that isn't text is skipped.
pub fn quotes(root: &Path, tracked: &[String], sources: &Sources) -> Vec<String> {
    let mut found = Vec::new();
    for path in tracked {
        let Ok(text) = fs::read_to_string(root.join(path)) else {
            continue;
        };
        for (line, from) in sources.find(&text) {
            found.push(format!("{path}:{line} quotes {from}"));
        }
    }
    found
}

/// The tracked files of the repository at `root`, from it.
pub fn tracked(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .map_err(|e| format!("can't run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let list = String::from_utf8_lossy(&out.stdout);
    Ok(list
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect())
}

/// A string's text, a boolean's word, or empty.
fn text_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Bool(word)) => word.to_string(),
        _ => String::new(),
    }
}

/// An expression without its `${{ }}`, its spaces run together.
fn bare(expression: &str) -> String {
    let trimmed = expression.trim();
    let inner = trimmed
        .strip_prefix("${{")
        .and_then(|inner| inner.strip_suffix("}}"))
        .unwrap_or(trimmed);
    inner.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What one workflow's jobs are checked against: its file's name and the
/// rules.
struct Workflow<'a> {
    file: &'a str,
    rules: &'a Leaks,
    /// The action's `uses:`, without a trailing `/`.
    action: &'a str,
    /// The guard that is false wherever the action is.
    guard: String,
}

impl Workflow<'_> {
    /// Whether `value` is `false`, as a word or the guard.
    fn is_false(&self, value: Option<&Value>) -> bool {
        let text = bare(&text_of(value));
        text == "false" || text == self.guard
    }

    /// Whether the step's `if:` holds the guard, so it never runs where
    /// the action is.
    fn never_runs(&self, step: &Value) -> bool {
        let condition = bare(&text_of(step.get("if")));
        !condition.contains("||") && condition.split("&&").any(|part| part.trim() == self.guard)
    }

    /// Whether the job checks the private files out.
    fn has_the_private_files(&self, steps: &[Value]) -> bool {
        steps.iter().any(|step| {
            let uses = text_of(step.get("uses"));
            uses.split('@')
                .next()
                .unwrap_or_default()
                .trim_end_matches('/')
                == self.action
        })
    }

    /// How the step of job `job` lets the private files out, if it does.
    fn leak(&self, job: &str, step: &Value) -> Option<String> {
        if self.never_runs(step) {
            return None;
        }
        let uses = text_of(step.get("uses"));
        let action = uses
            .split('@')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let with = step.get("with");
        let input = |key: &str| with.and_then(|with| with.get(key));
        let paths = text_of(input("path"));
        let paths: Vec<&str> = paths
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        if action == "swatinem/rust-cache" {
            let kept = self.is_false(input("cache-targets")) || self.is_false(input("save-if"));
            return (!kept).then(|| {
                "caches target/: rust-cache needs `cache-targets: false`, or `save-if: false` \
                 to only restore what a job without the private files saved"
                    .to_owned()
            });
        }
        if action.ends_with("/cache") || action.ends_with("/cache/save") {
            let target = paths
                .iter()
                .any(|path| path.split(['/', '\\']).any(|part| part == "target"));
            return target.then(|| "caches a `target` folder, whose builds embed them".to_owned());
        }
        let upload = ["/upload-artifact", "/upload-pages-artifact"];
        if upload.iter().any(|end| action.ends_with(end)) {
            let name = text_of(input("name"));
            let allowed = self.rules.uploads.iter().any(|upload| {
                upload.workflow == self.file
                    && upload.job == job
                    && (upload.artifact == name || paths.contains(&upload.artifact.as_str()))
            });
            return (!allowed).then(|| {
                "uploads an artifact, and a public repository's artifacts are anyone's: \
                 allow in `private_assets.leaks.uploads` only a release's package or what \
                 holds no build of them (a report)"
                    .to_owned()
            });
        }
        None
    }
}

/// What is wrong in the workflow `file` (its file name) of text `text`:
/// one line per step, naming the workflow, the job and the step, or why
/// it doesn't read.
pub fn check_workflow(file: &str, text: &str, rules: &Leaks) -> Result<Vec<String>, String> {
    read_workflow(file, text, rules).map(|(_, problems)| problems)
}

/// [`check_workflow`], with how many of its jobs have the private files.
fn read_workflow(file: &str, text: &str, rules: &Leaks) -> Result<(usize, Vec<String>), String> {
    let yaml: Value =
        serde_norway::from_str(text).map_err(|e| format!("{WORKFLOWS}/{file}: {e}"))?;
    let action = rules.action.trim_end_matches('/');
    let workflow = Workflow {
        file,
        rules,
        action,
        guard: format!(
            "hashFiles('{}/action.yml') == ''",
            action.trim_start_matches("./")
        ),
    };
    let mut problems = Vec::new();
    let mut private = 0;
    let jobs = yaml.get("jobs").and_then(Value::as_mapping);
    for (name, job) in jobs.into_iter().flatten() {
        let job_name = name.as_str().unwrap_or("?");
        let steps = job
            .get("steps")
            .and_then(Value::as_sequence)
            .map_or(&[][..], Vec::as_slice);
        if !workflow.has_the_private_files(steps) {
            continue;
        }
        private += 1;
        for (index, step) in steps.iter().enumerate() {
            let Some(why) = workflow.leak(job_name, step) else {
                continue;
            };
            let label = [step.get("name"), step.get("uses")]
                .into_iter()
                .map(text_of)
                .find(|t| !t.is_empty())
                .map_or_else(String::new, |t| {
                    format!(" ({})", t.split('@').next().unwrap_or_default())
                });
            problems.push(format!(
                "{WORKFLOWS}/{file}: job `{job_name}`: step {}{label} {why}",
                index + 1
            ));
        }
    }
    Ok((private, problems))
}

/// What [`workflows`] read: how many workflows, how many of their jobs
/// have the private files, and the problems of those jobs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Workflows {
    /// The workflows read.
    pub files: usize,
    /// Their jobs with a step that uses [`Leaks::action`].
    pub jobs: usize,
    /// One line per step that lets the private files out.
    pub problems: Vec<String>,
}

/// Every workflow (`*.yml`, `*.yaml`) in `root`'s [`WORKFLOWS`], checked
/// with [`check_workflow`].
pub fn workflows(root: &Path, rules: &Leaks) -> Result<Workflows, String> {
    let dir = root.join(WORKFLOWS);
    let mut read = Workflows::default();
    if !dir.is_dir() {
        return Ok(read);
    }
    let entries = fs::read_dir(&dir).map_err(|e| format!("can't read {WORKFLOWS}: {e}"))?;
    let mut files: Vec<String> = entries
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .filter(|name| has_extension(name, &["yml", "yaml"]))
        .collect();
    files.sort();
    for file in &files {
        let text = fs::read_to_string(dir.join(file))
            .map_err(|e| format!("can't read {WORKFLOWS}/{file}: {e}"))?;
        let (jobs, problems) = read_workflow(file, &text, rules)?;
        read.jobs += jobs;
        read.problems.extend(problems);
    }
    read.files = files.len();
    Ok(read)
}

/// `check-leaks` on the project in `root` with private files `private`:
/// what it prints, and whether it passed. Every problem goes to standard
/// error, the summary to standard output.
pub fn run(root: &Path, private: &PrivateAssets) -> Result<bool, String> {
    let rules = &private.leaks;
    let sources = Sources::read(root, private)?;
    let mut problems = Vec::new();
    if sources.is_empty() {
        println!(
            "check-leaks: no private script or map in {} to look for \
             (`private-assets` checks them out)",
            private.checkout
        );
    } else {
        let tracked: Vec<String> = tracked(root)?
            .into_iter()
            .filter(|path| searched(path, rules, &private.checkout))
            .collect();
        let found = quotes(root, &tracked, &sources);
        if found.is_empty() {
            println!(
                "check-leaks: {} tracked files quote no line or map row of the private files",
                tracked.len()
            );
        } else {
            eprintln!(
                "check-leaks: {} quote(s) of the private files, by place only:",
                found.len()
            );
            for quote in &found {
                eprintln!("  {quote}");
            }
            eprintln!(
                "a public file may name a private file or a line's id, but never quote its \
                 text or draw its map: read it from the private files, or test made-up ones"
            );
            problems.extend(found);
        }
    }
    let Workflows {
        files,
        jobs,
        problems: leaks,
        ..
    } = workflows(root, rules)?;
    if leaks.is_empty() {
        // The jobs are counted, so a game whose action has another name
        // (`leaks.action`) sees that none was read as one.
        println!(
            "check-leaks: {files} workflow(s), {jobs} job(s) with the private files ({}): \
             none caches target/ or uploads an artifact not allowed",
            rules.action
        );
    } else {
        eprintln!(
            "check-leaks: {} step(s) that keep a build of the private files where anyone may \
             read it:",
            leaks.len()
        );
        for leak in &leaks {
            eprintln!("  {leak}");
        }
        problems.extend(leaks);
    }
    Ok(problems.is_empty())
}

#[cfg(test)]
mod tests;
