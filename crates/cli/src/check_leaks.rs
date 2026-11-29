//! `check-leaks`: a game's public repository never quotes the private
//! files it builds with (the `shuyi-private-files` skill, §6). It runs on
//! a project whose `shuyi.ron` has `private_assets`, with its rules in
//! `private_assets.leaks` ([`Leaks`]).
//!
//! The lines and rows are read from the private checkout: every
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

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use shuyi_assets::dialogue::{Directive, Lines, Parsed, Step, parse_dlg};
use shuyi_assets::grid_map;

use crate::project::{Leaks, PrivateAssets};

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
            } => {
                let parts = blocks.next().map_or(&[][..], Vec::as_slice);
                let empty = Lines::default();
                let lines = |number: usize| parts.get(number).map_or(&empty, |part| &part.lines);
                said_in(then, lines(0), out);
                said_in(otherwise, lines(1), out);
            }
            Step::Place { .. } | Step::Clear { .. } | Step::Music(_) | Step::Directive(_) => {}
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

/// `check-leaks` on the project in `root` with private files `private`:
/// what it prints, and whether it passed. Every problem goes to standard
/// error, the summary to standard output.
pub fn run(root: &Path, private: &PrivateAssets) -> Result<bool, String> {
    let rules = &private.leaks;
    let sources = Sources::read(root, private)?;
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
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
