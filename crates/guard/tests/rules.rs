//! Each rule of the floor (ticket 3741): a refused form, an allowed form,
//! and a command whose text only mentions it, fed as a hook's JSON.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use shuyi_guard::{Call, World, judge, read_call};

#[derive(Default)]
struct Fake {
    vars: BTreeMap<&'static str, String>,
    branch: String,
    prs: BTreeMap<&'static str, u64>,
    gh_fails: bool,
    aliases: BTreeMap<&'static str, &'static str>,
}

impl World for Fake {
    fn var(&self, name: &str) -> Option<String> {
        self.vars.get(name).cloned()
    }

    fn branch(&self, _dir: &Path) -> Result<String, String> {
        Ok(self.branch.clone())
    }

    fn open_pr(&self, _dir: &Path, branch: &str) -> Result<Option<u64>, String> {
        if self.gh_fails {
            return Err("gh: not logged in".into());
        }
        Ok(self.prs.get(branch).copied())
    }

    fn alias(&self, _dir: &Path, name: &str) -> Option<String> {
        self.aliases.get(name).map(|a| (*a).to_owned())
    }
}

/// A folder of the system's temporary folder, and a repository outside it.
fn scratch() -> PathBuf {
    std::env::temp_dir().join("shuyi-guard-test")
}

fn repo() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(r"D:\work\engine")
    } else {
        PathBuf::from("/work/engine")
    }
}

fn world() -> Fake {
    let mut fake = Fake {
        branch: "t3741-guards".into(),
        ..Fake::default()
    };
    fake.vars
        .insert("TEMP", std::env::temp_dir().to_string_lossy().into_owned());
    fake.prs.insert("t3741-open", 812);
    fake.aliases.insert("p", "push -f");
    fake.aliases.insert("sh-pop", "!git stash pop");
    fake
}

fn payload(tool: &str, command: &str, cwd: &Path) -> String {
    serde_json::json!({
        "session_id": "s",
        "hook_event_name": "PreToolUse",
        "tool_name": tool,
        "tool_input": { "command": command },
        "cwd": cwd,
    })
    .to_string()
}

fn verdict_in(world: &Fake, tool: &str, command: &str, cwd: &Path) -> Result<(), String> {
    let call: Call = match read_call(&payload(tool, command, cwd)) {
        Ok(Some(call)) => call,
        other => panic!("`{command}` isn't read as a shell call: {other:?}"),
    };
    judge(&call, world, cwd)
}

#[track_caller]
fn refused(tool: &str, command: &str) -> String {
    match verdict_in(&world(), tool, command, &repo()) {
        Err(message) => message,
        Ok(()) => panic!("`{command}` ({tool}) passed"),
    }
}

#[track_caller]
fn passes(tool: &str, command: &str) {
    if let Err(message) = verdict_in(&world(), tool, command, &repo()) {
        panic!("`{command}` ({tool}) was refused: {message}");
    }
}

#[test]
fn a_forced_push_is_refused_in_every_spelling() {
    for command in [
        "git -C sub push -f",
        "git push origin +main",
        "git push --force",
        "git push --force-with-lease origin t3741-guards",
        "git push -uf origin HEAD",
        "git push --mirror",
        "cd sub && git push origin HEAD +refs/heads/x:refs/heads/x",
        "/usr/bin/git push -f",
        "git p",
        "bash -c 'git push -f'",
        "echo \"$(git push --force)\"",
        "nice -n 10 git push -f",
    ] {
        let message = refused("Bash", command);
        assert!(message.contains("a forced push"), "{command}: {message}");
        assert!(message.contains("Allowed: a plain `git push`"), "{message}");
    }
}

#[test]
fn a_plain_push_and_text_about_force_pass() {
    for command in [
        "git push",
        "git push -u origin HEAD",
        "git push origin HEAD:refs/heads/t3741-guards",
        "git push --dry-run --force",
        "git commit -m \"never push --force\"",
        "git commit -m \"$(cat <<'EOF'\nNever git push -f; never --no-verify.\nEOF\n)\"",
        "echo 'git push -f' | grep force",
        "grep -rn -- '--force' docs",
        "SHUYI_WIP_PUSH=1 git push",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn the_shared_stash_is_never_popped_bare() {
    for command in [
        "git stash pop",
        "git stash drop",
        "git stash clear",
        "git stash pop --index",
    ] {
        let message = refused("Bash", command);
        assert!(message.contains("git stash apply <sha>"), "{message}");
    }
    for command in [
        "git stash apply 1a2b3c",
        "git stash push -u -m t3741-wip",
        "git stash list --format='%H %gs'",
        "git stash drop 'stash@{2}'",
        "git commit -m 'never git stash pop'",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn skipping_the_hooks_is_refused() {
    for command in [
        "git commit --no-verify -m x",
        "git commit -nm x",
        "git commit -a -n",
        "git push --no-verify",
        "git merge --no-verify main",
        "git commit $FLAGS -m x",
    ] {
        refused("Bash", command);
    }
    let message = refused("Bash", "git commit --no-verify -m x");
    assert!(message.contains("SHUYI_WIP_PUSH=1 git push"), "{message}");
    for command in [
        "git commit -m 'why --no-verify is refused'",
        "git commit -F msg.txt",
        "git commit -m \"$msg\"",
        "git commit -am x",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn core_hooks_path_is_never_changed() {
    for command in [
        "git config core.hooksPath /dev/null",
        "git config --unset core.hooksPath",
        "git config --global core.HooksPath x",
        "git config set core.hooksPath x",
        "git config unset core.hooksPath",
        "git config --remove-section core",
        "git -c core.hooksPath=/dev/null commit -m x",
        "git --config-env=core.hooksPath=X commit -m x",
        "GIT_CONFIG_PARAMETERS=\"'core.hooksPath'='x'\" git commit -m x",
        "export GIT_CONFIG_PARAMETERS=\"$P\"",
        "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=x git commit",
        "export GIT_CONFIG_COUNT=1",
        "env GIT_CONFIG_KEY_0=core.hookspath git status",
        "git config alias.p 'push -f'",
    ] {
        refused("Bash", command);
    }
    for command in [
        "git config --get core.hooksPath",
        "git config core.hooksPath",
        "git config core.hooksPath scripts/git-hooks && echo set once per clone",
        "git config user.name x",
        "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=user.name GIT_CONFIG_VALUE_0=x git commit",
        "git -c user.email=t@example.com commit -m x",
        "echo 'git config core.hooksPath x'",
    ] {
        passes("Bash", command);
    }
}

#[test]
fn discarding_work_needs_a_scratch_folder() {
    for command in [
        "git reset --hard",
        "git clean -fdx",
        "git clean --force",
        "git -C sub reset --hard HEAD~1",
    ] {
        let message = refused("Bash", command);
        assert!(message.contains("no scratch folder"), "{message}");
    }
    let temp = scratch();
    let in_temp = |command: &str| verdict_in(&world(), "Bash", command, &temp);
    assert_eq!(in_temp("git reset --hard"), Ok(()));
    assert_eq!(in_temp("git clean -fdx"), Ok(()));
    let cd = format!("cd {} && git reset --hard", temp.display()).replace('\\', "/");
    assert_eq!(verdict_in(&world(), "Bash", &cd, &repo()), Ok(()));
    assert_eq!(
        verdict_in(&world(), "Bash", "cd \"$TEMP/x\" && git clean -f", &repo()),
        Ok(())
    );
    // A subshell's `cd` ends with it.
    assert!(
        verdict_in(
            &world(),
            "Bash",
            &format!("(cd {}) && git reset --hard", temp.display()).replace('\\', "/"),
            &repo()
        )
        .is_err()
    );
    assert!(
        verdict_in(
            &world(),
            "Bash",
            "cd \"$SOMEWHERE\" && git reset --hard",
            &repo()
        )
        .is_err()
    );
    passes("Bash", "git reset --soft HEAD~1");
    passes("Bash", "git clean -n");
}

#[test]
fn an_open_prs_branch_is_never_renamed() {
    let mut open = world();
    open.branch = "t3741-open".into();
    let message = verdict_in(&open, "Bash", "git branch -m t3741-new", &repo()).unwrap_err();
    assert!(message.contains("open PR #812"), "{message}");
    assert!(
        verdict_in(
            &world(),
            "Bash",
            "git branch -M t3741-open t3741-new",
            &repo()
        )
        .is_err()
    );
    assert!(
        verdict_in(
            &world(),
            "Bash",
            "gh api -X POST repos/o/r/branches/t3741-open/rename -f new_name=x",
            &repo()
        )
        .is_err()
    );
    passes("Bash", "git branch -m t3741-new");
    passes("Bash", "git branch -d old");
    let mut offline = world();
    offline.gh_fails = true;
    let message = verdict_in(&offline, "Bash", "git branch -m t3741-new", &repo()).unwrap_err();
    assert!(message.contains("not logged in"), "{message}");
}

#[test]
fn powershell_is_read_as_powershell() {
    for command in [
        "git stash pop",
        "git commit --no-verify -m x",
        "& git.exe push -f",
        "& 'C:\\Program Files\\Git\\cmd\\git.exe' -C sub push --force",
        "$env:GIT_CONFIG_PARAMETERS = \"'core.hookspath'=''\"; git commit -m x",
        "[Environment]::SetEnvironmentVariable('GIT_CONFIG_KEY_0', 'core.hooksPath')",
        "Set-Item -Path env:GIT_CONFIG_COUNT -Value 1",
        "Start-Process git -ArgumentList 'push','-f'",
        "Get-ChildItem | ForEach-Object { git stash pop }",
        "Invoke-Expression 'git push -f'",
        "pwsh -Command \"git push -f\"",
        "git reset --hard",
    ] {
        refused("PowerShell", command);
    }
    for command in [
        "git commit -m \"never push --force\"",
        "git commit -m @'\nnever git stash pop\n'@",
        "git stash apply 1a2b3c",
        "$env:SHUYI_WIP_PUSH = '1'; git push",
        "Write-Output 'git push -f'",
    ] {
        passes("PowerShell", command);
    }
}

#[test]
fn what_cant_be_read_is_refused() {
    for command in ["git push \"unclosed", "echo $(git push", "git commit -m 'x"] {
        let message = refused("Bash", command);
        assert!(message.contains("can't read"), "{message}");
    }
    refused("PowerShell", "git push \"unclosed");
    refused("Bash", "$GIT push -f");
    refused("Bash", "eval \"$CMD\"");
    refused("Bash", "git push origin $REF");
    assert!(read_call("not json").is_err());
    assert!(read_call("{\"tool_name\": \"Bash\", \"tool_input\": {}}").is_err());
}

#[test]
fn other_tools_and_harnesses() {
    // A hook matched wider than the shell lets other tools through.
    let edit = serde_json::json!({ "tool_name": "Edit", "tool_input": { "file_path": "x" } });
    assert_eq!(read_call(&edit.to_string()), Ok(None));
    // Cursor's `beforeShellExecution` names no tool: both shells are read.
    let cursor = serde_json::json!({ "command": "git push -f", "cwd": repo() }).to_string();
    let call = read_call(&cursor).unwrap().unwrap();
    assert!(call.cursor);
    assert!(judge(&call, &world(), &repo()).is_err());
    let fine = serde_json::json!({ "command": "git status", "cwd": repo() }).to_string();
    let call = read_call(&fine).unwrap().unwrap();
    assert_eq!(judge(&call, &world(), &repo()), Ok(()));
    // Codex's shell, an argv.
    let codex = serde_json::json!({
        "tool_name": "shell",
        "tool_input": { "command": ["git", "push", "-f"] },
    });
    let call = read_call(&codex.to_string()).unwrap().unwrap();
    assert!(judge(&call, &world(), &repo()).is_err());
}
