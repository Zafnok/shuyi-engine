//! `cargo xtask check-install`: every page that says how to install
//! `shuyi` says it with the same lines (ticket 3562). The install script's
//! one-liner for Linux and macOS, PowerShell's for Windows, then `shuyi
//! setup --yes`, as [`LINES`] holds them, in each of [`DOCS`]; each script's
//! own header names its line. A line that runs one of the scripts some
//! other way (another address, another shell) is an error too, so the
//! pages can't drift apart one at a time.
//!
//! It also holds `.github/workflows/binaries.yml`, which makes the archives
//! the scripts download, to the rules of a release workflow: no permission
//! at the top, `contents: write` on its upload job alone, and its three
//! triggers.

use std::fs;
use std::path::Path;

/// The site's address, where `site/static/` is served.
const SITE: &str = "https://zafnok.github.io/shuyi-engine";

/// The one-liner for Linux and macOS.
pub const SH: &str = "curl -fsSL https://zafnok.github.io/shuyi-engine/install.sh | sh";

/// The one-liner for Windows' PowerShell.
pub const PS: &str = "irm https://zafnok.github.io/shuyi-engine/install.ps1 | iex";

/// What installs the rest, once `shuyi` is there.
pub const SETUP: &str = "shuyi setup --yes";

/// The install lines, in order.
pub const LINES: [&str; 3] = [SH, PS, SETUP];

/// The pages that give the install lines, from the root.
pub const DOCS: [&str; 5] = [
    "site/content/learn/book/quick-start.md",
    "site/content/learn/book/before-you-start.md",
    "site/llms-header.md",
    "README.md",
    "skills/shuyi-new-game/SKILL.md",
];

/// The scripts, each with the line its header gives.
pub const SCRIPTS: [(&str, &str); 2] = [
    ("site/static/install.sh", SH),
    ("site/static/install.ps1", PS),
];

/// The workflow that makes the archives.
pub const WORKFLOW: &str = ".github/workflows/binaries.yml";

/// Checks the files under `root`: one error per missing or different line.
pub fn run(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let read = |file: &str, errors: &mut Vec<String>| match fs::read_to_string(root.join(file)) {
        Ok(text) => Some(text),
        Err(e) => {
            errors.push(format!("{file}: {e}"));
            None
        }
    };
    for file in DOCS {
        if let Some(text) = read(file, &mut errors) {
            errors.extend(check(file, &text, &LINES));
        }
    }
    for (file, line) in SCRIPTS {
        if let Some(text) = read(file, &mut errors) {
            errors.extend(check(file, &text, &[line]));
        }
    }
    if let Some(text) = read(WORKFLOW, &mut errors) {
        errors.extend(workflow(&text));
    }
    errors
}

/// A line of `text` with its leading spaces, comment marks (`#`) and
/// prompts (`$`, `>`, `PS>`) taken off.
fn bare(line: &str) -> &str {
    line.trim_start()
        .trim_start_matches(['#', '>', '$', ' '])
        .trim_start_matches("PS> ")
        .trim_end()
}

/// The errors of the file `file`, whose text is `text`, that must give
/// each of `lines`: one per line it lacks, and one per line that runs an
/// install script any other way than they do.
pub fn check(file: &str, text: &str, lines: &[&str]) -> Vec<String> {
    let mut errors = Vec::new();
    for want in lines {
        if !text.lines().any(|line| bare(line) == *want) {
            errors.push(format!(
                "{file}: no line `{want}` (crates/xtask/src/install_lines.rs)"
            ));
        }
    }
    let scripts = [
        (format!("{SITE}/install.sh"), SH),
        (format!("{SITE}/install.ps1"), PS),
    ];
    for (number, line) in text.lines().enumerate() {
        let line = bare(line);
        let runs = |name: &str| {
            line.contains(&format!("/{name} |")) || line.contains(&format!("/{name}|"))
        };
        for (name, want) in [("install.sh", SH), ("install.ps1", PS)] {
            if runs(name) && !line.starts_with(want) {
                errors.push(format!(
                    "{file}:{}: `{line}` runs the install script otherwise than `{want}`",
                    number + 1
                ));
            }
        }
        // A link to a script at another address than the site's.
        for (address, want) in &scripts {
            let name = address.rsplit('/').next().unwrap_or_default();
            if line.contains(&format!("/{name}"))
                && line.contains("://")
                && !line.contains(address.as_str())
                && (line.starts_with("curl") || line.starts_with("irm") || line.starts_with("iwr"))
            {
                errors.push(format!(
                    "{file}:{}: `{line}` downloads {name} from elsewhere than `{want}`",
                    number + 1
                ));
            }
        }
    }
    errors
}

/// The errors of the binaries workflow's text: its triggers, and its
/// permissions (none at the top, `contents: write` on one job).
pub fn workflow(text: &str) -> Vec<String> {
    let yaml: serde_norway::Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(e) => return vec![format!("{WORKFLOW}: {e}")],
    };
    let mut errors = Vec::new();
    let on = yaml.get("on");
    for trigger in ["push", "workflow_call", "workflow_dispatch"] {
        if on.and_then(|on| on.get(trigger)).is_none() {
            errors.push(format!("{WORKFLOW}: no `{trigger}` trigger"));
        }
    }
    let tags = on
        .and_then(|on| on.get("push"))
        .and_then(|push| push.get("tags"))
        .and_then(serde_norway::Value::as_sequence)
        .is_some_and(|tags| tags.iter().any(|tag| tag.as_str() == Some("v*")));
    if !tags {
        errors.push(format!("{WORKFLOW}: `push` is not on the tags `v*`"));
    }
    let top = yaml.get("permissions");
    if !top
        .and_then(serde_norway::Value::as_mapping)
        .is_some_and(serde_norway::Mapping::is_empty)
    {
        errors.push(format!("{WORKFLOW}: the top's permissions are not `{{}}`"));
    }
    let jobs = yaml
        .get("jobs")
        .and_then(serde_norway::Value::as_mapping)
        .map(|jobs| jobs.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    let writers: Vec<&str> = jobs
        .iter()
        .filter(|(_, job)| {
            job.get("permissions")
                .and_then(|p| p.get("contents"))
                .and_then(serde_norway::Value::as_str)
                == Some("write")
        })
        .filter_map(|(name, _)| name.as_str())
        .collect();
    if writers != ["release"] {
        errors.push(format!(
            "{WORKFLOW}: `contents: write` is on the jobs {writers:?}, not on `release` alone"
        ));
    }
    for (name, job) in &jobs {
        if job.get("permissions").is_none() {
            errors.push(format!(
                "{WORKFLOW}: the job `{}` names no permissions",
                name.as_str().unwrap_or_default()
            ));
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page that gives the lines as the docs do.
    fn page() -> String {
        format!(
            "# Install\n\n```bash\n{SH}\n```\n\n```powershell\n{PS}\n```\n\nThen:\n\n```bash\n{SETUP}\n```\n"
        )
    }

    #[test]
    fn the_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(run(&root), Vec::<String>::new());
    }

    #[test]
    fn a_page_with_the_lines_passes() {
        assert_eq!(check("a.md", &page(), &LINES), Vec::<String>::new());
        // As a comment, or with the version's arguments after it.
        let script = format!("#   {SH}\n#   {SH} -s -- --version 0.1.0\n");
        assert_eq!(check("install.sh", &script, &[SH]), Vec::<String>::new());
    }

    #[test]
    fn a_page_without_a_line_fails() {
        let text = page().replace(SETUP, "shuyi doctor");
        assert_eq!(
            check("a.md", &text, &LINES),
            ["a.md: no line `shuyi setup --yes` (crates/xtask/src/install_lines.rs)"]
        );
    }

    #[test]
    fn a_page_whose_line_differs_fails() {
        let text = page().replace("| sh", "| bash");
        let errors = check("a.md", &text, &LINES);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(
            errors[0].starts_with("a.md: no line `curl -fsSL"),
            "{errors:?}"
        );
        assert!(errors[1].contains("a.md:4: `curl -fsSL https://zafnok.github.io/shuyi-engine/install.sh | bash` runs the install script otherwise"), "{errors:?}");
        let elsewhere = format!(
            "{}\ncurl -fsSL https://example.com/install.sh -o i.sh\n",
            page()
        );
        let errors = check("a.md", &elsewhere, &LINES);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("downloads install.sh from elsewhere"),
            "{errors:?}"
        );
        let ps = page().replace("| iex", "| Invoke-Expression");
        assert_eq!(check("a.md", &ps, &LINES).len(), 2);
    }

    #[test]
    fn the_workflows_rules() {
        let good = "on:\n  push:\n    tags: [\"v*\"]\n  workflow_call:\n  workflow_dispatch:\n\
                    permissions: {}\njobs:\n  build:\n    permissions:\n      contents: read\n\
                    \x20 release:\n    permissions:\n      contents: write\n";
        assert_eq!(workflow(good), Vec::<String>::new());
        let wide = good.replace("permissions: {}", "permissions:\n  contents: write");
        assert_eq!(
            workflow(&wide),
            [format!("{WORKFLOW}: the top's permissions are not `{{}}`")]
        );
        let two = good.replace("contents: read", "contents: write");
        assert_eq!(workflow(&two).len(), 1, "{:?}", workflow(&two));
        let untagged = good.replace("[\"v*\"]", "[\"*\"]");
        assert_eq!(
            workflow(&untagged),
            [format!("{WORKFLOW}: `push` is not on the tags `v*`")]
        );
    }
}
