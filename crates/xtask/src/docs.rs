//! `cargo xtask check-docs`: every Markdown file in the repository has a home
//! in the docs map, `docs/README.md` (ticket 2810). A file is covered by a
//! relative link in the map to the file itself or to a folder that holds it.
//! Links that don't resolve are `check-links`'s to report.
//!
//! It also holds the map's first row: each workspace crate's doc (`//!` in
//! its `src/lib.rs`) names every `pub mod` that isn't `#[doc(hidden)]`
//! ([`crate_docs`], ticket 3533).

use std::fs;
use std::path::{Component, Path};

use crate::links::{display_path, markdown_files, percent_decode, relative_links};

/// The map, from the repository's root.
const MAP: &str = "docs/README.md";
/// Files never checked, by name: a `CLAUDE.md` only points to `AGENTS.md`.
const UNCHECKED_NAMES: &[&str] = &["CLAUDE.md"];
/// Folders never checked, by path from the root: `tickets/` has its own row.
const UNCHECKED_DIRS: &[&str] = &["tickets"];

/// Checks every `*.md` file under `repo_root` against the map and returns
/// every file the map doesn't cover (empty means clean).
pub fn run(repo_root: &Path) -> Vec<String> {
    let map = repo_root.join(MAP);
    let text = match fs::read_to_string(&map) {
        Ok(text) => text,
        Err(e) => return vec![format!("{MAP}: {e} (the docs map; the document skill)")],
    };
    let covered: Vec<Vec<String>> = relative_links(&text)
        .into_iter()
        .filter_map(|(_, dest)| resolve(&dest))
        .collect();

    let mut files = Vec::new();
    let mut errors = Vec::new();
    if let Err(e) = markdown_files(repo_root, repo_root, &mut files) {
        errors.push(format!("{}: {e}", repo_root.display()));
    }
    files.sort();
    for file in files {
        let display = display_path(repo_root, &file);
        let parts: Vec<String> = display.split('/').map(str::to_string).collect();
        if !is_checked(&display, &parts) {
            continue;
        }
        if !covered.iter().any(|link| parts.starts_with(link)) {
            errors.push(format!(
                "{display}: not in the docs map; add a row to {MAP} (the document skill)"
            ));
        }
    }
    errors
}

fn is_checked(display: &str, parts: &[String]) -> bool {
    display != MAP
        && !parts
            .last()
            .is_some_and(|name| UNCHECKED_NAMES.contains(&name.as_str()))
        && !parts
            .first()
            .is_some_and(|dir| UNCHECKED_DIRS.contains(&dir.as_str()))
}

/// The path from the repository's root that `dest`, a link in the map,
/// names, one entry per component; `None` when it climbs above the root.
/// The path is worked out from the text only: whether it exists is
/// `check-links`'s concern.
fn resolve(dest: &str) -> Option<Vec<String>> {
    let path = dest.split(['#', '?']).next().unwrap_or(dest);
    let path = percent_decode(path);
    let (mut parts, rel) = match path.strip_prefix('/') {
        Some(rel) => (Vec::new(), rel.to_string()),
        None => (vec!["docs".to_string()], path),
    };
    for component in Path::new(&rel).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts)
}

/// Checks that each workspace crate's doc names its public modules, and
/// returns one line per module it misses (empty means clean). The crates
/// are the root `Cargo.toml`'s `members`, each `dir/*` read as every folder
/// in `dir`; a member without a `src/lib.rs` has no crate doc to check.
pub fn crate_docs(repo_root: &Path) -> Vec<String> {
    let manifest = match fs::read_to_string(repo_root.join("Cargo.toml")) {
        Ok(text) => text,
        Err(e) => return vec![format!("Cargo.toml: {e}")],
    };
    let mut libs = Vec::new();
    for member in workspace_members(&manifest) {
        match member.strip_suffix("/*") {
            Some(dir) => {
                let Ok(entries) = fs::read_dir(repo_root.join(dir)) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    libs.push(format!("{dir}/{name}/src/lib.rs"));
                }
            }
            None => libs.push(format!("{member}/src/lib.rs")),
        }
    }
    libs.sort();
    let mut errors = Vec::new();
    for lib in libs {
        let Ok(text) = fs::read_to_string(repo_root.join(&lib)) else {
            continue;
        };
        let doc = crate_doc(&text);
        for module in public_modules(&text) {
            if !names(&doc, &module) {
                errors.push(format!(
                    "{lib}: the crate doc doesn't name `pub mod {module}`; name it in a \
                     line of the `//!` doc, as [`{module}`] (docs/README.md, the first row)"
                ));
            }
        }
    }
    errors
}

/// The entries of the `members` array of a `[workspace]` manifest.
fn workspace_members(manifest: &str) -> Vec<String> {
    let Some(start) = manifest.find("members") else {
        return Vec::new();
    };
    let rest = &manifest[start..];
    let (Some(open), Some(close)) = (rest.find('['), rest.find(']')) else {
        return Vec::new();
    };
    rest[open + 1..close]
        .split(',')
        .map(|entry| entry.trim().trim_matches('"').to_string())
        .filter(|entry| !entry.is_empty())
        .collect()
}

/// The crate's own doc: the text of its `//!` lines, and of each inner
/// attribute that gives it (`#![cfg_attr(feature = "x", doc = "…")]`,
/// whose text rustdoc shows when the feature is on, as docs.rs builds it).
fn crate_doc(lib: &str) -> String {
    let mut doc = Vec::new();
    let mut attribute = String::new();
    let mut depth = 0i32;
    for line in lib.lines() {
        if depth > 0 || line.starts_with("#![") {
            attribute.push_str(line);
            attribute.push('\n');
            depth += bracket_depth(line);
            if depth <= 0 {
                depth = 0;
                if attribute.contains("doc =") || attribute.contains("doc=") {
                    doc.push(std::mem::take(&mut attribute));
                }
                attribute.clear();
            }
        } else if let Some(text) = line.trim_start().strip_prefix("//!") {
            doc.push(text.to_string());
        }
    }
    doc.join("\n")
}

/// The names of the modules a crate root declares `pub mod`, at the top
/// level, leaving out those marked `#[doc(hidden)]`. A `cfg` changes
/// nothing: rustdoc shows a module whatever builds it. Attributes, one
/// line or several, and comments between them and the module are read.
fn public_modules(lib: &str) -> Vec<String> {
    let mut modules = Vec::new();
    let mut hidden = false;
    let mut attribute = String::new();
    let mut depth = 0i32;
    for line in lib.lines() {
        if depth > 0 || line.starts_with("#[") {
            attribute.push_str(line);
            depth += bracket_depth(line);
            if depth <= 0 {
                depth = 0;
                let compact: String = attribute.split_whitespace().collect();
                hidden |= compact.contains("doc(hidden)");
                attribute.clear();
            }
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if let Some(rest) = line.strip_prefix("pub mod ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !hidden && !name.is_empty() {
                modules.push(name);
            }
        }
        hidden = false;
    }
    modules
}

/// How many more `[` than `]` the line holds.
fn bracket_depth(line: &str) -> i32 {
    line.chars()
        .map(|c| match c {
            '[' => 1,
            ']' => -1,
            _ => 0,
        })
        .sum()
}

/// Whether the crate doc names `module`: in backticks, alone (which an
/// intra-doc link [`name`] holds) or as the start of a path (`name::Item`).
fn names(doc: &str, module: &str) -> bool {
    doc.contains(&format!("`{module}`")) || doc.contains(&format!("`{module}::"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A temporary repository with `files` written in it, and the map's text.
    fn temp_repo(unique: &str, map: Option<&str>, files: &[&str]) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "xtask-check-docs-test-{unique}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs")).unwrap();
        if let Some(map) = map {
            fs::write(root.join(MAP), map).unwrap();
        }
        for file in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "# X\n").unwrap();
        }
        root
    }

    fn uncovered(file: &str) -> String {
        format!("{file}: not in the docs map; add a row to docs/README.md (the document skill)")
    }

    #[test]
    fn a_file_linked_directly_is_covered() {
        let root = temp_repo(
            "direct",
            Some("[f](formats.md) [r](../README.md) [a](/AGENTS.md#rules)\n"),
            &["docs/formats.md", "README.md", "AGENTS.md"],
        );
        assert_eq!(run(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_link_to_a_folder_covers_what_it_holds() {
        let root = temp_repo(
            "folder",
            Some("[adr](adr/) [t](../templates)\n"),
            &["docs/adr/0001-a.md", "templates/grid/AGENTS.md"],
        );
        assert_eq!(run(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_uncovered_file_is_named() {
        let root = temp_repo(
            "uncovered",
            Some("[f](formats.md) and `templates/*/AGENTS.md`\n"),
            &["docs/formats.md", "docs/x.md", "templates/grid/AGENTS.md"],
        );
        assert_eq!(
            run(&root),
            vec![
                uncovered("docs/x.md"),
                uncovered("templates/grid/AGENTS.md")
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_sibling_folder_with_the_same_start_does_not_cover() {
        let root = temp_repo("sibling", Some("[ad](ad)\n"), &["docs/adr/x.md"]);
        assert_eq!(run(&root), vec![uncovered("docs/adr/x.md")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn claude_md_tickets_and_skipped_folders_are_not_checked() {
        let root = temp_repo(
            "unchecked",
            Some("# Map\n"),
            &[
                "CLAUDE.md",
                "templates/grid/CLAUDE.md",
                "tickets/open/2001-x.md",
                "target/doc/x.md",
                ".claude/worktrees/w/x.md",
            ],
        );
        assert_eq!(run(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_map_is_an_error() {
        let root = temp_repo("missing", None, &[]);
        let errors = run(&root);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("docs/README.md: "), "{errors:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn resolves_links_from_the_map_folder() {
        assert_eq!(
            resolve("formats.md"),
            Some(vec!["docs".into(), "formats.md".into()])
        );
        assert_eq!(resolve("../README.md#x"), Some(vec!["README.md".into()]));
        assert_eq!(
            resolve("./adr/a%20b.md"),
            Some(vec!["docs".into(), "adr".into(), "a b.md".into()])
        );
        assert_eq!(
            resolve("/crates/cli"),
            Some(vec!["crates".into(), "cli".into()])
        );
        assert_eq!(resolve("../../x.md"), None);
    }

    /// A workspace of one crate, `crates/a`, whose `src/lib.rs` is `lib`.
    fn crate_repo(unique: &str, lib: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "xtask-crate-docs-test-{unique}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/a/src")).unwrap();
        fs::create_dir_all(root.join("crates/no-lib/src")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/*\", \"tools/x\"]\n",
        )
        .unwrap();
        fs::write(root.join("crates/a/src/lib.rs"), lib).unwrap();
        root
    }

    fn missed(module: &str) -> String {
        format!(
            "crates/a/src/lib.rs: the crate doc doesn't name `pub mod {module}`; name it in \
             a line of the `//!` doc, as [`{module}`] (docs/README.md, the first row)"
        )
    }

    #[test]
    fn a_crate_doc_that_names_its_modules_passes() {
        let root = crate_repo(
            "names",
            "//! A crate: [`grid`] and `rng::SimRng`.\n#![cfg_attr(\n    feature = \"bots\",\n    doc = \"- the [`bots`]\"\n)]\n\n\
             pub mod bots;\npub mod grid;\npub mod rng;\nmod private;\npub(crate) mod inner;\n",
        );
        assert_eq!(crate_docs(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_crate_doc_that_misses_a_module_names_it() {
        let root = crate_repo(
            "misses",
            "//! A crate: [`grid`], and a grid-like path.\n\npub mod grid;\n/// The path.\npub mod path;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("path")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_hidden_module_is_not_asked_for() {
        let root = crate_repo(
            "hidden",
            "//! A crate.\n\n#[cfg(feature = \"fuzz\")]\n#[doc(hidden)]\npub mod fuzz;\n\
             #[doc(\n    hidden\n)]\n// Only the tests use it.\npub mod probe;\npub mod after;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("after")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_module_behind_a_cfg_is_still_asked_for() {
        let root = crate_repo(
            "cfg",
            "//! A crate.\n\n#[cfg(all(\n    feature = \"link\",\n    not(target_arch = \"wasm32\")\n))]\npub mod log_sink;\n\
             pub mod prelude {\n    pub mod inner {}\n}\n",
        );
        assert_eq!(
            crate_docs(&root),
            vec![missed("log_sink"), missed("prelude")]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn real_crates_name_their_modules() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let errors = crate_docs(repo_root);
        assert!(errors.is_empty(), "unnamed: {errors:#?}");
    }

    #[test]
    fn real_repo_is_covered() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let errors = run(repo_root);
        assert!(errors.is_empty(), "uncovered: {errors:#?}");
    }
}
