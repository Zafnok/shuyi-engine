use super::*;

/// The loader of an x86-64 Linux program.
const LD: &str = "/lib64/ld-linux-x86-64.so.2";

/// A 64-bit little-endian ELF header with `kinds` as its program headers,
/// each `PT_INTERP` one pointing at `path` after them.
pub(in crate::export) fn elf(kinds: &[u32], path: &str) -> Vec<u8> {
    let mut bytes = b"\x7fELF\x02\x01\x01".to_vec();
    bytes.resize(0x40, 0);
    let table = 0x40u64;
    bytes[0x20..0x28].copy_from_slice(&table.to_le_bytes());
    bytes[0x36..0x38].copy_from_slice(&56u16.to_le_bytes());
    let count = u16::try_from(kinds.len()).unwrap();
    bytes[0x38..0x3a].copy_from_slice(&count.to_le_bytes());
    let at = 0x40 + 56 * kinds.len() as u64;
    let size = path.len() as u64 + 1;
    for kind in kinds {
        let mut header = vec![0u8; 56];
        header[0..4].copy_from_slice(&kind.to_le_bytes());
        header[8..16].copy_from_slice(&at.to_le_bytes());
        header[32..40].copy_from_slice(&size.to_le_bytes());
        bytes.extend(header);
    }
    bytes.extend(path.as_bytes());
    bytes.push(0);
    bytes
}

#[test]
fn the_loader_is_the_programs_interp_header() {
    // A `PT_LOAD` first, then the `PT_INTERP`, as a linker writes them.
    assert_eq!(interpreter(&elf(&[1, PT_INTERP], LD)).as_deref(), Some(LD));
    let arm = "/lib/ld-linux-aarch64.so.1";
    assert_eq!(interpreter(&elf(&[PT_INTERP], arm)).as_deref(), Some(arm));
}

#[test]
fn a_program_without_a_loader_or_another_file_has_none() {
    assert_eq!(interpreter(&elf(&[1, 2], LD)), None);
    assert_eq!(interpreter(b"MZ, a Windows program"), None);
    assert_eq!(interpreter(b""), None);
    // 32-bit, or cut short: nothing read past the end.
    let mut thirty_two = elf(&[PT_INTERP], LD);
    thirty_two[4] = 1;
    assert_eq!(interpreter(&thirty_two), None);
    let whole = elf(&[PT_INTERP], LD);
    for len in [0x30, 0x50, whole.len() - 3] {
        assert_eq!(interpreter(&whole[..len]), None, "{len}");
    }
}

#[test]
fn the_text_fills_in_each_hole_once_as_a_quoted_word() {
    let text = text("Lune's Café", "lune.bin", Some(LD));
    assert!(text.starts_with("#!/bin/sh\n"), "{text}");
    assert!(!text.contains('\r'));
    assert!(text.contains("\ngame='Lune'\\''s Café'\n"), "{text}");
    assert!(text.contains("\nprogram='lune.bin'\n"), "{text}");
    assert!(text.contains(&format!("\nloader='{LD}'\n")), "{text}");
    for hole in HOLES {
        assert!(!text.contains(hole), "{hole} in {text}");
    }
    // A name that holds a hole isn't filled in again.
    let named = super::text("@PROGRAM@ @LOADER@", "a.bin", None);
    assert!(named.contains("\ngame='@PROGRAM@ @LOADER@'\n"), "{named}");
    assert!(named.contains("\nprogram='a.bin'\nloader=''\n"), "{named}");
}

#[test]
fn the_program_is_bin_beside_the_launcher() {
    assert_eq!(program_name("hello-grid"), "hello-grid.bin");
}

/// The launcher run by `sh`: a stub loader whose list is `listed`, a stub
/// program that writes its arguments and exits 7, and a stub `zenity`
/// that writes its arguments, in a folder of their own.
#[cfg(unix)]
mod run {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use super::super::text;

    /// A fresh folder for `name` under the system's temporary folder.
    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("shuyi-launcher-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).unwrap();
        dir
    }

    /// Writes the script `body` at `path`, executable.
    fn script(path: &Path, body: &str) {
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The game in `dir`: its launcher `game`, the program `game.bin` and
    /// the loader `ld.so`, whose `--list` prints `listed`; `zenity` in
    /// `dir/bin`.
    fn game(dir: &Path, listed: &str, loader: Option<&Path>) -> PathBuf {
        let ld = dir.join("ld.so");
        script(
            &ld,
            &format!("[ \"$1\" = --list ] || exit 9\nprintf '%s\\n' '{listed}'"),
        );
        let ran = dir.join("ran.txt");
        script(
            &dir.join("game.bin"),
            &format!("printf '%s\\n' \"$@\" > '{}'\nexit 7", ran.display()),
        );
        let zenity = dir.join("zenity.txt");
        script(
            &dir.join("bin/zenity"),
            &format!("printf '%s\\n' \"$@\" > '{}'", zenity.display()),
        );
        let launcher = dir.join("game");
        let loader = loader.unwrap_or(&ld).to_string_lossy().into_owned();
        script(&launcher, "");
        fs::write(&launcher, text("Lune Café", "game.bin", Some(&loader))).unwrap();
        launcher
    }

    /// Runs `launcher` with `args`, `DISPLAY` set if `display`, and only
    /// `dir/bin` and the system's folders on `PATH`.
    fn start(launcher: &Path, dir: &Path, display: bool, args: &[&str]) -> Output {
        let mut command = Command::new(launcher);
        command
            .args(args)
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", dir.join("bin").display()),
            )
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY");
        if display {
            command.env("DISPLAY", ":99");
        }
        command.output().unwrap()
    }

    const NONE_MISSING: &str = "\tlinux-vdso.so.1 (0x00007ffd)\n\tlibasound.so.2 => /usr/lib/libasound.so.2 (0x00007f00)\n\t/lib64/ld-linux-x86-64.so.2 (0x00007f01)";
    const TWO_MISSING: &str = "\tlinux-vdso.so.1 (0x00007ffd)\n\tlibasound.so.2 => not found\n\tlibfoo.so.3 => not found\n\tlibc.so.6 => /usr/lib/libc.so.6 (0x00007f00)";

    #[test]
    fn with_every_library_found_it_is_the_program() {
        let dir = folder("found");
        let launcher = game(&dir, NONE_MISSING, None);
        let output = start(&launcher, &dir, true, &["--one", "two words"]);
        assert_eq!(output.status.code(), Some(7), "{output:?}");
        let ran = fs::read_to_string(dir.join("ran.txt")).unwrap();
        assert_eq!(ran, "--one\ntwo words\n");
        assert!(output.stderr.is_empty(), "{output:?}");
        assert!(!dir.join("zenity.txt").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_library_is_named_with_its_packages_and_the_program_never_runs() {
        let dir = folder("missing");
        let launcher = game(&dir, TWO_MISSING, None);
        let output = start(&launcher, &dir, false, &[]);
        assert_eq!(output.status.code(), Some(127), "{output:?}");
        assert!(!dir.join("ran.txt").exists());
        assert!(!dir.join("zenity.txt").exists(), "no desktop, no dialog");
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(
            said.starts_with("Lune Café can't start: this system lacks 2 libraries it needs."),
            "{said}"
        );
        for needle in [
            "\nlibasound.so.2, in the package:\n",
            "Debian 13, Ubuntu 24.04 and later: libasound2t64\n",
            "Debian 12, Ubuntu 23.10 and earlier: libasound2\n",
            "Fedora: alsa-lib\n",
            "Arch: alsa-lib\n",
            "\nlibfoo.so.3\n",
        ] {
            assert!(said.contains(needle), "{needle:?} in {said}");
        }
        assert!(!said.contains("libc.so.6"), "{said}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn with_a_desktop_the_same_words_show_in_zenity() {
        let dir = folder("zenity");
        let launcher = game(&dir, "\tlibudev.so.1 => not found", None);
        let output = start(&launcher, &dir, true, &[]);
        assert_eq!(output.status.code(), Some(127), "{output:?}");
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(
            said.contains("lacks a library it needs. Install it "),
            "{said}"
        );
        assert!(said.contains("Debian, Ubuntu: libudev1\n"), "{said}");
        let shown = fs::read_to_string(dir.join("zenity.txt")).unwrap();
        assert!(
            shown.starts_with("--error\n--no-markup\n--title=Lune Café\n--text="),
            "{shown}"
        );
        assert!(
            shown.ends_with(&format!("--text={said}")),
            "{shown}\n{said}"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_system_without_the_loader_is_told_which() {
        let dir = folder("no-loader");
        let gone = dir.join("no-such-ld.so");
        let launcher = game(&dir, NONE_MISSING, Some(&gone));
        let output = start(&launcher, &dir, false, &[]);
        assert_eq!(output.status.code(), Some(127), "{output:?}");
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(
            said.contains(&format!("lacks {}, the loader", gone.display())),
            "{said}"
        );
        assert!(!dir.join("ran.txt").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn started_through_a_link_elsewhere_it_finds_the_program_beside_it() {
        let dir = folder("link");
        let launcher = game(&dir, NONE_MISSING, None);
        let link = dir.join("bin/lune-cafe");
        std::os::unix::fs::symlink(&launcher, &link).unwrap();
        let output = start(&link, &dir, false, &["x"]);
        assert_eq!(output.status.code(), Some(7), "{output:?}");
        assert_eq!(fs::read_to_string(dir.join("ran.txt")).unwrap(), "x\n");
        fs::remove_dir_all(&dir).unwrap();
    }
}
