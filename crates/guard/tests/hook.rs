//! The hook end to end (ticket 3741): `scripts/guard-hook.sh` fed a
//! harness's JSON, with the guard built, missing, failing to build and
//! crashing; and the guard run in a game whose code doesn't compile.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const GUARD: &str = env!("CARGO_BIN_EXE_shuyi-guard");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `sh`: on Windows, Git's, beside `git`.
fn sh() -> PathBuf {
    if Command::new("sh").arg("-c").arg("exit 0").status().is_ok() {
        return PathBuf::from("sh");
    }
    let exec = Command::new("git")
        .arg("--exec-path")
        .output()
        .expect("git runs");
    let exec = PathBuf::from(String::from_utf8_lossy(&exec.stdout).trim());
    // `<git>/mingw64/libexec/git-core`, and `<git>/bin/sh.exe`.
    let git = exec.ancestors().nth(3).expect("git's folder");
    let sh = git.join("bin").join("sh.exe");
    assert!(sh.exists(), "no sh at {}", sh.display());
    sh
}

fn payload(command: &str, cwd: &Path) -> String {
    serde_json::json!({
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": { "command": command },
        "cwd": cwd,
    })
    .to_string()
}

fn run(mut command: Command, input: &str, cwd: &Path) -> Output {
    let mut child = command
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("it starts");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn hook(guard: &[&str], input: &str) -> Output {
    let mut command = Command::new(sh());
    command
        .arg(root().join("scripts/guard-hook.sh"))
        .args(guard);
    run(command, input, &root())
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A scratch folder of this test's own.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-guard-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    dir
}

#[test]
fn the_hook_passes_the_guards_answer() {
    let refused = hook(&[GUARD], &payload("git -C sub push -f", &root()));
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    assert!(stderr(&refused).contains("a forced push"));
    let passed = hook(
        &[GUARD],
        &payload("git commit -m \"never push --force\"", &root()),
    );
    assert_eq!(passed.status.code(), Some(0), "{}", stderr(&passed));
}

#[test]
fn a_missing_guard_blocks_the_call() {
    let output = hook(
        &["shuyi-guard-that-is-not-installed"],
        &payload("git status", &root()),
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("cargo install --locked --git"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_guard_that_fails_to_build_blocks_the_call() {
    let dir = scratch("broken");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"broken-guard\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.rs"),
        "fn main() { this does not compile }\n",
    )
    .unwrap();
    let manifest = dir.join("Cargo.toml");
    let output = hook(
        &[
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            &manifest.to_string_lossy(),
        ],
        &payload("git status", &root()),
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("exited 101"),
        "{}",
        stderr(&output)
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_crashing_guard_blocks_the_call() {
    let output = hook(&["sh", "-c", "exit 3"], &payload("git status", &root()));
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("exited 3"), "{}", stderr(&output));
}

/// A game's hook runs the installed binary, which never builds the game.
#[test]
fn the_guard_runs_in_a_game_whose_code_doesnt_compile() {
    let game = scratch("game");
    std::fs::write(
        game.join("Cargo.toml"),
        "[package]\nname = \"game\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(game.join("src/main.rs"), "fn main() { broken(\n").unwrap();
    let refused = run(
        Command::new(GUARD),
        &payload("git push --force", &game),
        &game,
    );
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    let passed = run(Command::new(GUARD), &payload("cargo build", &game), &game);
    assert_eq!(passed.status.code(), Some(0), "{}", stderr(&passed));
    let _ = std::fs::remove_dir_all(game);
}

#[test]
fn cursors_hook_gets_json() {
    let input = serde_json::json!({ "command": "git stash pop", "cwd": root() }).to_string();
    let output = run(Command::new(GUARD), &input, &root());
    assert_eq!(output.status.code(), Some(2));
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["permission"], "deny");
    let input = serde_json::json!({ "command": "git status", "cwd": root() }).to_string();
    let output = run(Command::new(GUARD), &input, &root());
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["permission"], "allow");
}

#[test]
fn input_that_isnt_json_is_refused() {
    let output = run(Command::new(GUARD), "git push -f", &root());
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("fails closed"),
        "{}",
        stderr(&output)
    );
}
