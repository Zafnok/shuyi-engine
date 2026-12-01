//! `new`'s template, the skill pack it copies into a game and the engine's
//! target profiles are embedded from `templates/shuyi-default`, `skills/`
//! and `targets/` at the repository's root, outside this crate's folder:
//! `shuyi-embed` writes their tables, and watches them, so a change there
//! rebuilds `shuyi`.
//!
//! So are the corpus `docs` searches (ADR-0154): the Learn pages, the
//! book's snippets, the tutorial's files the snippets show, and the
//! examples' `.md` files and what the search reads of their `.rs` files:
//! [`example_text`] of each, which this script writes under `$OUT_DIR`
//! and embeds instead of the file (ticket 3727).

use std::fs;
use std::path::{Path, PathBuf};

#[path = "src/contract/docs/example_text.rs"]
mod example_text;

use example_text::example_text;

/// What the examples' and the tutorial's tables leave out: everything but
/// the text `docs` reads (`.rs` and `.md`, and the tutorial's files a
/// snippet shows), and the builds' and tools' folders.
const NOT_TEXT: [&str; 19] = [
    "**/target/**",
    // What a game's tools write (`bench`'s and `export`'s reports, which
    // are Markdown too): embedding them would rebuild `shuyi` after each
    // run, and the corpus would depend on what ran before.
    "**/dist/**",
    "**/.sentry-native/**",
    "**/*.png",
    "**/*.snap",
    "**/*.lock",
    "**/.gitignore",
    "**/*.map",
    "**/*.meta",
    "**/*.json",
    "**/*.dlg",
    "**/*.dat",
    "**/*.bin",
    "**/*.bdf",
    "**/*.txt",
    "**/*.wav",
    "**/*.ogg",
    "**/*.ttf",
    "**/*.toml",
];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/contract/docs/example_text.rs");
    shuyi_embed::Table::new("templates")
        .dir("../../templates/shuyi-default")
        .write();
    shuyi_embed::Table::new("skills")
        .dir("../../skills")
        .write();
    shuyi_embed::Table::new("targets")
        .dir("../../targets")
        .write();
    // Without the pages the site's build generates (ignored by git), so
    // the corpus doesn't depend on whether the site was built first: the
    // problem codes' pages are in it from their table already.
    shuyi_embed::Table::new("learn")
        .dir("../../site/content/learn")
        .skip("book/guides/**")
        .skip("errors/**")
        .write();
    shuyi_embed::Table::new("snippets")
        .dir("../../site/snippets")
        .skip("**/target/**")
        .write();
    examples_text();
    // The tutorial's steps: only the files a snippet shows (`step=`), its
    // crates' code, data and tests; not the builds, the art or the maps.
    let mut tutorial = shuyi_embed::Table::new("tutorial").dir("../../site/tutorial");
    for pattern in NOT_TEXT {
        // A snippet shows a level's map and a test's frame.
        if !matches!(pattern, "**/*.txt" | "**/*.map") {
            tutorial = tutorial.skip(pattern);
        }
    }
    tutorial
        .skip("**/font/**")
        .skip("**/examples/**")
        .skip("**/.cargo/**")
        .write();
}

/// Writes the examples' table: each `.rs` file's [`example_text`] and each
/// `.md` file as it is, under `$OUT_DIR/examples-text` at its path, then
/// that folder embedded as `examples`. Their tests are in it too, which
/// the search reads only the `//!` lines of. It watches the sources, and
/// not what it writes: a path written during the run is newer than the
/// run, and would rerun this script on every build.
fn examples_text() {
    let source = Path::new("../../examples");
    let skip: Vec<String> = NOT_TEXT
        .iter()
        .chain(&["**/*.ron"])
        .map(|pattern| (*pattern).to_owned())
        .collect();
    let walk = shuyi_embed::walk(source, &skip).unwrap_or_else(|error| panic!("examples: {error}"));
    let out = std::env::var_os("OUT_DIR").map_or_default(PathBuf::from);
    let text = out.join("examples-text");
    // What a removed example left there goes too.
    if text.exists() {
        fs::remove_dir_all(&text).unwrap_or_else(|error| panic!("{}: {error}", text.display()));
    }
    for entry in &walk.files {
        let extension = Path::new(&entry.path).extension();
        let rust = extension.is_some_and(|e| e.eq_ignore_ascii_case("rs"));
        if !rust && !extension.is_some_and(|e| e.eq_ignore_ascii_case("md")) {
            continue;
        }
        let read = fs::read_to_string(&entry.file)
            .unwrap_or_else(|error| panic!("{}: {error}", entry.file.display()));
        let written = if rust { example_text(&read) } else { read };
        let to = text.join(&entry.path);
        if let Some(folder) = to.parent() {
            fs::create_dir_all(folder)
                .unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
        }
        fs::write(&to, written).unwrap_or_else(|error| panic!("{}: {error}", to.display()));
    }
    // A folder, so that a file added to it reruns this script, and each
    // file read.
    for path in walk
        .folders
        .iter()
        .chain(walk.files.iter().map(|entry| &entry.file))
    {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    shuyi_embed::Table::new("examples")
        .dir(&text)
        .write_to(Path::new("."), &out)
        .unwrap_or_else(|error| panic!("shuyi-embed: table `examples`: {error}"));
}
