//! What the tests that run the repository's shell scripts share.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository's root.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `sh`: on Windows, Git's, beside `git`.
pub fn sh() -> PathBuf {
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

/// A new folder of the system's temporary folder, for one test.
pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-guard-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    dir
}
