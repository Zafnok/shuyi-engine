//! Shuyi Engine's tools, `shuyi`: the tool contract's operations (`new`,
//! `check`, `lint`, `modules`, `add`, `run`, `scene`, `replay`, `clip`, `compare`, `crash`, `playtest`, `autobalance`,
//! `import`, `bake`, `export`, `doctor`, `explain`, `docs`, `changes`, `attach`, each with `--json`; [`contract`]),
//! the exporters `export` runs ([`export`]), the contract as
//! an MCP server with a session (`mcp`, `mcp install`; [`mcp`]), and `frame-png`, `font-atlas`, `app-info`,
//! `glyph-tiles`, `check-keys`, `check-text`, `check-leaks`, `check-skills`, `lang-status`,
//! `web`, `private-assets` and, with the `corners` feature, `corners`,
//! each a module of library functions with a
//! thin wrapper here; `repos`, which puts the game on GitHub with its
//! private files' repository, keys and secrets (its `--help`; not part
//! of the library's API: it acts on the developer's GitHub account); `reveal`,
//! the reveal kit, the evidence a game keeps before its first public
//! footage (its `--help`; not part of the library's API); `preview`, the
//! hosted preview, the game served to visitors as pictures from this
//! machine (its `--help`; not part of the library's API); `preview-worker`,
//! one visitor's session of the hosted preview, the game played as pictures
//! from this machine (not part of the library's API); `bench`, which plays the game's benchmark scenarios
//! and gates them against its targets' budgets (`docs/targets/README.md`); the engine's modules as `modules` and `add` read them
//! ([`catalog`]); templates made of parts, which `new` composes
//! ([`template`]); the engine's skill pack, which `new` copies into a game
//! and `check-skills` checks ([`skills`]); the notices a package carries
//! ([`notices`]); and the pool of threads the slow
//! ones play on ([`pool`]); and the seed and the trim of a repository's
//! worktrees' build output ([`worktrees`]), as `seed-target` and
//! `trim-targets` (not operations of the contract: they act on the
//! repository's other worktrees).
//!
//! They run on a project: the folder holding a `shuyi.ron`
//! ([`project`]), which says what each command scans and builds; `new`,
//! `doctor`, `explain`, `docs`, `changes`, `attach`, `crash`, `schema` and `check-skills` need none. The commands that run the game itself
//! get what they need from it ([`GameTools`]) in a program of its own that
//! calls [`main_with`], and `shuyi` runs that program (`shuyi.ron`'s
//! `game`) for them. A game on the short path gives [`BasicTools`]
//! ([`basic`]).
//!
//! A CLI tool prints to stdout by design, so `print_stdout` is allowed here.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![allow(clippy::print_stdout)]

pub mod app_info;
pub mod basic;
mod bench;
pub mod catalog;
pub mod check_keys;
pub mod check_leaks;
pub mod check_text;
pub mod codec;
pub mod contract;
#[cfg(feature = "corners")]
pub mod corners;
pub mod export;
pub mod font_atlas;
pub mod frame_png;
pub mod game;
pub mod glyph_tiles;
pub mod lang_status;
pub mod mcp;
pub mod notices;
pub mod pool;
mod preview;
pub mod private_assets;
pub mod project;
mod repos;
mod reveal;
pub mod rust_lines;
mod sha256;
pub mod skills;
pub mod template;
mod text_font;
#[cfg(feature = "toy")]
pub mod toy;
pub mod watch;
pub mod web;
pub mod worktrees;

use std::path::{Path, PathBuf};

use contract::Op;
use contract::codes;

pub use basic::BasicTools;
pub use game::{
    AutobalancePlan, GameArg, GameAudio, GameBake, GameLang, GameOption, GameTools, OneBitSkin,
    PlaytestPlan, Tunable, check_start, game_arg,
};
pub use project::Project;
/// JSON, for the scenes a game gives ([`contract::session::Scene::data`]).
pub use serde_json;
/// The test card, a generated test image for sprite items (it lives with
/// the raster in `shuyi-ui`).
pub use shuyi_ui::frame::raster::test_card;

/// What a game's tool program and its tests name (ADR-0161), with `use
/// shuyi_cli::prelude::*;`: the game's tools ([`GameTools`], [`BasicTools`]
/// and their plans), [`main_with`], the project, and the contract's
/// operations a game's tests call, with their inputs and outputs (`check`,
/// `run` and `scene`, `replay`, `playtest`, `autobalance`, `import`,
/// `bake`, the session's types and the targets' profiles), and
/// `frame-png`'s scripts, shots and pictures.
pub mod prelude {
    pub use crate::codec::{decode_png, encode_png};
    pub use crate::contract::Answer;
    pub use crate::contract::autobalance::{AutobalanceInput, AutobalanceOutput, autobalance};
    pub use crate::contract::bake::{BakeInput, bake};
    pub use crate::contract::check::{CheckInput, check, targets};
    pub use crate::contract::clip::{
        ClipInput, ClipOutput, CompareInput, CompareOutput, clip, compare,
    };
    pub use crate::contract::import::{ImportInput, Importers, import};
    pub use crate::contract::playtest::{PlaytestInput, PlaytestOutput, Summary, playtest};
    pub use crate::contract::replay::{Record, ReplayInput, ReplayRun, replay, ticks, turns};
    pub use crate::contract::run::{RunInput, keys, run, run_at, scene, scene_at};
    pub use crate::contract::session::{Event, Headless, Scene, Session, SessionInput};
    pub use crate::contract::target::{Level, TargetCheck, engine_profiles, one_bit};
    pub use crate::frame_png::{Capture, Image, Painter, Script, Shot, Step, sheet};
    pub use crate::project::Config;
    pub use crate::{
        AutobalancePlan, BasicTools, GameArg, GameAudio, GameBake, GameLang, GameOption, GameTools,
        OneBitSkin, PlaytestPlan, Project, Tunable, main_with, serde_json,
    };
}

/// The commands of `shuyi` that aren't operations of the contract
/// ([`Op::ALL`]), as [`usage`] lists them: with the contract's operations
/// and the MCP session's tools, the commands a skill may name
/// ([`skills::check`]). A slice, so that a new command changes no type.
pub const COMMANDS: &[&str] = &[
    "schema",
    "mcp",
    "mcp-host",
    "check-keys",
    "check-text",
    "check-leaks",
    "check-skills",
    "lang-status",
    "font-atlas",
    "app-info",
    "glyph-tiles",
    "corners",
    "frame-png",
    "web",
    "private-assets",
    "repos",
    "reveal",
    "bench",
    "bench-play",
    "preview",
    "preview-worker",
    "trim-targets",
    "seed-target",
    "setup",
];

/// The usage text's part on the tool contract's operations.
const CONTRACT: &str = "\
the tool contract (each also with --json; a wrong argument prints its usage):
  new <dir> [--template NAME]        make a new game from the engine's template: grid, blank;
                                     --answers FILE, --set QUESTION=ANSWER pick its parts
  check [--baked]                    every error of the game's content, with file and line;
                                     --baked: and every way its pack differs from its sources
  check --target <id | all>          whether the frame, its text and the controls fit a target
  lint                               the game's code: check-keys, check-text and the rules
                                     crate's fence, each finding with file and line
  modules                            the engine's modules by concern, and the ones the game has on
  add <module>                       turn a module on: its feature in Cargo.toml, its skill
  run [steps] [--frames N]          play a key script headless: screens, scene, events, sounds
  run --watch                        the game in its window, its files on disk reloading as
                                     they change (a debug build)
  scene [steps]                     the scene on screen after a script
  replay <record> [<other>] [--any-stamp]
                                     a state hash per step; where two runs part; a
                                     record made by another build: refused, or run
  replay --crash <report> [--any-stamp]
                                     a crash report's record of play, run once: ok while
                                     it plays to its end, and where it panics if it does
  clip [<out.gif>] [steps] [--from N] [--to N] [--stride N]
                                     a span of a headless run's frames as a GIF, with no
                                     window: the same replay gives the same bytes
  compare [<out.gif>] --file <path> --field <name> --a <ron> --b <ron> [steps]
                                     one replay played with a setting at two values: the
                                     clips side by side, and the scene's numbers at the end
  crash <report> [--symbols <file>]  read a crash report: the panic, the versions, the
                                     frames (named from its build's debug file with
                                     --symbols) and the log (no project needed)
  playtest [--stage ID] [--entrant NAME] [--tries N]
                                     each named bot's tries, on every core, against the
                                     game's bands (or none), and what they were the last
                                     run; --json: each try's commands and record
  autobalance [--stage ID] [--budget N] [--time SECONDS] [--apply]
                                     change the stage until each named bot is in its band:
                                     the changes, before and after; --apply writes it
  import <file> [--print]            read a file through the format registry
  bake [--target <id>] [--out <file>]
                                     bake the game's sources into one pack: sizes and times
  export <windows | linux | macos | web | playdate> [--out <dir>] [--release] [--run]
                                     check the game against the target, then build and package
                                     it, with NOTICES.txt, export-report.json and
                                     exposure-report.json
  doctor                             check the toolchain and say how to fix it
  sfx <preset | file.sfx.ron> [--seed N] [--out <file.sfx.ron>] [--wav <file.wav>]
                                     a sound effect from a preset or a file: its text,
                                     length and peak; --out writes it, --wav renders it
  explain [<code>]                   every problem code (SH2003), or one code's page
  docs <words…> [--limit N] [--kind K]
                                     search the engine's docs, skills, examples and codes
  changes [--from <rev>] [--to <rev>] [--feed <file | URL>]
                                     what changed in the engine since the game's pin, from
                                     the engine's change feed, and where the game's code
                                     holds what a migration renames (no project needed)
  attach <host:port> --token <t> [steps] [--screenshot <file.png>]
                                     a running debug build over the live link: play steps
                                     as a player, then its screens, frame, log and picture
  schema [<name> | --out <dir>]      the contract's JSON schemas
  mcp                                serve the contract over MCP (stdio), with a session
  mcp --ready                        build the server and the game's tool program, then exit
  mcp install [--dry-run] [--yes]    register the server with the agents found here
";

/// The usage text, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!(
        "\
usage: {command} <command>

{CONTRACT}
commands:
  setup [--yes]                      list what doctor finds missing, each with the command
                                     that installs it; --yes runs them in order
  check-keys                         fail on keys hard-coded in game code or text
  check-text                         count screen text still written as literals,
                                     and fail on a screen that reads a data name itself
  check-leaks                        with private files: fail on a tracked file quoting a
                                     private script line or map row, or a workflow job
                                     with them that caches target/ or uploads an artifact
  check-skills [<dir>] [--tickets <dir>]
                                     check a skill pack (skills/ or .claude/skills/): each
                                     skill's frontmatter, the commands and files it names,
                                     its length, its worked example and its problem codes
  lang-status <code> [--only ui|data|dialogue] [--file <dlg>]
                                     list a language pack's missing, stale and orphaned text
  font-atlas [--no-text] [--wide <wide.bdf>] [--bold <bold.bdf>] <font.bdf>... <out-dir>
                                     build the font atlas from BDF fonts, with the characters
                                     the game's text uses; --no-text: without them; --wide:
                                     two cells wide from a font twice as wide (Japanese);
                                     --bold: the font's bold face, for key caps
  app-info [--check]                 write who the game is ({file}'s `app`) as its Rust
                                     constant; --check: fail if it is out of date
  glyph-tiles                        draw a tileset of the font's glyphs on colored squares
  corners [--check] <recipe.corners.ron>...
                                     make each terrain's corner sheet from its recipe, a PNG
                                     at its `out`; --check: fail if one is missing or stale
                                     (shuyi-cli's `corners` feature)
  frame-png <out.png> [steps]        render a scripted game frame to a PNG; with --every and
                                     --count, frames over time as a sheet, an APNG or a
                                     GIF; --preview: the game's preview.png from its
                                     {file}'s `preview`; --shot NAME, --shots: its
                                     pictures in shots/ from its `shots` (frame-png --help)
  bench [--target <id>] [--scenario <name>] [--out <dir>] [--no-instructions]
                                     gate each *.bench.ron scenario's instructions (Valgrind),
                                     heap peak and package size against its targets' budgets;
                                     --long [--twice]: *.long.ron runs stay flat (bench --help)
  web [--release] [--<feature>...]   build and package the web (WASM) build
  preview [--port N] [...]           serve the game to visitors as pictures from this
                                     machine, never its program or files (preview --help)
  private-assets [--library | --pin] fetch the private files into their checkout, or pin it
  repos [--dry-run] [--json] [...]   put the game on GitHub: it creates its repository, its
                                     private files' one, their deploy keys and secrets on
                                     your account (repos --help)
  reveal <prepare | verify | commit | open>
                                     the reveal kit: the approved captures, the store page,
                                     the builds' hashes and receipts, sealed by one digest
                                     and checked anywhere (reveal --help)
  trim-targets [--idle-days N] [--dry-run] [--stale-hashes] [--merged]
                                     delete the incremental caches of this repository's
                                     idle worktrees' target/, never a worktree
                                     (trim-targets --help)
  seed-target --into <worktree>      in the warm checkout: start a new worktree's target/
                                     from this one's, before its first build
                                     (seed-target --help)
  mcp-host                           the game's side of `mcp`: JSON lines on stdin and stdout
  preview-worker [--frames N] [--scale N] [game options]
                                     one visitor's game of the hosted preview: each action
                                     on stdin, a JSON line, answered with the frame after it
  bench-play <file> --out <file>     the game's side of `bench`: one scenario, its frames

`{command} --version` says which version this is. It runs on the project in
the first folder from here up that holds a {file} (new, doctor, setup, sfx, explain, docs, changes, attach, crash, schema, check-skills, mcp, reveal verify
and reveal open need none). An error has a problem
code: `{command} explain <code>` says what it means. The exit code is 0
when it passed, 1 when not, 2 for a wrong command, and 3 for a setup to fix
({command} doctor, {file}) before running it again.",
        file = project::FILE
    )
}

/// Runs the command `args` on the project of the working folder, with the
/// game's tools if this is the game's tool program, and returns the exit
/// code: 0 for success, 1 for a failed check or step, 2 for wrong
/// arguments (`SH0nnn`), 3 for a setup to fix before running it again
/// (`SH1nnn`: no project, a project file that lacks what the command
/// needs, no game tool program, cargo that doesn't start).
pub fn main_with(args: impl Iterator<Item = String>, game: Option<&dyn GameTools>) -> u8 {
    let args: Vec<String> = args.collect();
    let here = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let project = Project::find(&here);
    if let [flag] = args.as_slice()
        && (flag == "--version" || flag == "-V")
    {
        println!("shuyi {}", env!("CARGO_PKG_VERSION"));
        return 0;
    }
    if let Some((name, rest)) = args.split_first() {
        let command = project
            .as_ref()
            .map_or("shuyi", |project| project.config.command());
        if let Some(code) = contract::cli::without_project(name, rest, &here, command) {
            return code;
        }
        if name == "check-skills" {
            return check_skills(&here, rest, command);
        }
        if name == "import" && project.is_err() {
            let (json, rest) = contract::cli::split_json(rest);
            let importers = game.map_or_else(contract::import::Importers::standard, |game| {
                game.importers()
            });
            let limit = "no project here: only the engine's standard kinds were tried";
            return contract::cli::import(json, &rest, &importers, &here, Some(limit), "shuyi");
        }
    }
    match project {
        Ok(project) => run(&project, &args, game),
        Err((code, e)) => {
            let (name, rest) = args
                .split_first()
                .map_or(("shuyi", &[][..]), |(name, rest)| (name.as_str(), rest));
            let exit = contract::cli::setup_failed(name, rest, code, &e);
            // An op asked for JSON gets the answer alone.
            if Op::named(name).is_none() || !contract::cli::split_json(rest).0 {
                eprintln!("{}", usage("shuyi"));
            }
            exit
        }
    }
}

/// `mcp-host` on `project`: served by the game's tools if they are at hand,
/// else in the game's tool program.
fn mcp_host(project: &Project, args: &[String], game: Option<&dyn GameTools>) -> u8 {
    match game {
        Some(game) => {
            if cfg!(windows) {
                // The server's `start` relinks this program.
                mcp::aside::this_program();
            }
            let stdin = std::io::stdin();
            mcp::host::serve(
                game,
                project.clone(),
                stdin.lock(),
                std::io::stdout().lock(),
            )
        }
        // It says so if the project names no game tool program.
        None => game::run_in_game_program(project, "mcp-host", args),
    }
}

/// `preview-worker` on `project`: served by the game's tools if they are
/// at hand, else in the game's tool program.
fn preview_worker(project: &Project, args: &[String], game: Option<&dyn GameTools>) -> u8 {
    match game {
        Some(game) => {
            let stdin = std::io::stdin();
            preview::worker::serve(game, args, stdin.lock(), std::io::stdout().lock())
        }
        None => game::run_in_game_program(project, "preview-worker", args),
    }
}

/// Whether op `name` with `args`, one that checks targets, runs in the game's
/// tool program: when `project` names one, unless it is `export --plan`, which
/// reads the project file alone.
fn in_tools(project: &Project, name: &str, args: &[String]) -> bool {
    project.config.game.is_some() && !(name == "export" && args.iter().any(|arg| arg == "--plan"))
}

/// Runs the command `args` on `project`, with the game's tools if they are
/// at hand (otherwise a command that runs the game runs the game's tool
/// program), and returns the exit code (see [`main_with`]).
pub fn run(project: &Project, args: &[String], game: Option<&dyn GameTools>) -> u8 {
    let command = project.config.command();
    let Some((name, args)) = args.split_first() else {
        println!("{}", usage(command));
        return 2;
    };
    if let Some(code) = contract::cli::without_project(name, args, &project.root, command) {
        return code;
    }
    if name == "check-skills" {
        let here = std::env::current_dir().unwrap_or_else(|_| project.root.clone());
        return check_skills(&here, args, command);
    }
    if name == "run" && args.iter().any(|arg| arg == "--watch") {
        return watch::main(project, args);
    }
    if name == "mcp-host" {
        return mcp_host(project, args, game);
    }
    if name == "lint" {
        // On the project's files and cargo: in this program or the game's.
        return contract::cli::lint(project, args, &contract::lint::ThisMachine);
    }
    if name == "modules" || name == "add" {
        // On the project's files and its engine's: in this program or the
        // game's.
        return contract::cli::modules_or_add(project, name, args);
    }
    if contract::cli::checks_targets(name, args) {
        // The controls need the game's tools: in its tool program.
        let checked = |game| {
            if name == "export" {
                contract::cli::export(project, args, game)
            } else {
                contract::cli::check_targets(project, args, game)
            }
        };
        return match game {
            Some(game) => checked(Some(game)),
            None if in_tools(project, name, args) => game::run_in_game_program(project, name, args),
            None => checked(None),
        };
    }
    if contract::cli::runs_the_game(name) {
        return match game {
            Some(game) => contract::cli::with_game(project, name, args, game),
            None if name == "import" && project.config.game.is_none() => {
                let (json, rest) = contract::cli::split_json(args);
                let limit = format!(
                    "{} names no game tool program: only the engine's standard kinds were tried",
                    project::FILE
                );
                contract::cli::import(
                    json,
                    &rest,
                    &contract::import::Importers::standard(),
                    &project.root,
                    Some(&limit),
                    command,
                )
            }
            None if project.config.game.is_none() => contract::cli::no_game(name, args),
            None => game::run_in_game_program(project, name, args),
        };
    }
    let outcome = match name.as_str() {
        "check-keys" => check_keys(project, args),
        "check-text" => check_text(project, args),
        "check-leaks" => Ok(check_leaks(project, args)),
        "lang-status" => match game {
            Some(game) => Ok(lang_status(project, args, game)),
            None => Ok(game::run_in_game_program(project, name, args)),
        },
        "font-atlas" => match game {
            None if project.config.game.is_some() && !args.iter().any(|a| a == NO_TEXT) => Ok(
                game::run_in_game_program(project, name, &from_the_root(project, args)),
            ),
            game => font_atlas(project, args, game),
        },
        "app-info" => app_info(project, args),
        "glyph-tiles" => glyph_tiles(project, args),
        "corners" => Ok(corners(project, args, game)),
        "frame-png" => match game {
            Some(game) => Ok(frame_png(project, args, game)),
            None => Ok(game::run_in_game_program(project, name, args)),
        },
        // Builds the game's tool program and runs it: from either program.
        "bench" => Ok(bench::main(project, args)),
        "bench-play" => match game {
            Some(game) => Ok(bench::play_main(project, args, game)),
            None => Ok(game::run_in_game_program(project, name, args)),
        },
        "web" => web(project, args),
        "preview" => match game {
            Some(game) => Ok(preview::main(project, args, game)),
            None => Ok(game::run_in_game_program(project, name, args)),
        },
        "preview-worker" => Ok(preview_worker(project, args, game)),
        "private-assets" => private_assets(project, args),
        "repos" => Ok(repos::main(project, args)),
        other => Ok(other_command(project, other, args)),
    };
    outcome.unwrap_or_else(|missing| {
        contract::cli::setup_failed(name, args, codes::PROJECT_FILE, &missing)
    })
}

/// The commands on the repository's worktrees, which need no game and run
/// in either program ([`worktrees`]), or else an unknown command: its exit
/// code.
fn other_command(project: &Project, name: &str, args: &[String]) -> u8 {
    if let Some(code) = worktrees::command::main(project, name, args) {
        return code;
    }
    let command = project.config.command();
    let error = format!("unknown command: {name}");
    eprint!(
        "{}",
        codes::said(command, codes::WRONG_ARGUMENTS.0, &error, None)
    );
    eprintln!("{}", usage(command));
    2
}

/// A command's exit code, or the error that the project file lacks its
/// part (a [`codes::PROJECT_FILE`] problem).
type Outcome = Result<u8, String>;

fn check_keys(project: &Project, args: &[String]) -> Outcome {
    let rules = project.part(&project.config.check_keys, "check_keys")?;
    if !args.is_empty() {
        eprintln!("usage: {} check-keys", project.config.command());
        return Ok(2);
    }
    let errors = check_keys::run(rules, &project.root);
    if errors.is_empty() {
        println!("check-keys: OK");
        return Ok(0);
    }
    eprintln!("check-keys: {} hard-coded key(s)", errors.len());
    for error in &errors {
        eprintln!("  {error}");
    }
    Ok(1)
}

fn check_text(project: &Project, args: &[String]) -> Outcome {
    let rules = project.part(&project.config.check_text, "check_text")?;
    if !args.is_empty() {
        eprintln!("usage: {} check-text", project.config.command());
        return Ok(2);
    }
    let (hits, mut errors) = check_text::run(rules, &project.root);
    print!(
        "{}",
        check_text::report(&rules.dir, &hits, rules.max_literals)
    );
    errors.extend(check_text::run_names(rules, &project.root));
    for error in &errors {
        eprintln!("check-text: {error}");
    }
    Ok(
        match check_text::verdict(&rules.hint, hits.len(), rules.max_literals) {
            Ok(note) => {
                if let Some(note) = note {
                    println!("{note}");
                }
                u8::from(!errors.is_empty())
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        },
    )
}

/// `check-leaks`: 0 when no tracked file quotes the private files and no
/// job with them keeps a build of them, or when the project has none; 1
/// when one does or the files can't be read; 2 for wrong arguments.
fn check_leaks(project: &Project, args: &[String]) -> u8 {
    if !args.is_empty() {
        eprintln!("usage: {} check-leaks", project.config.command());
        return 2;
    }
    let Some(private) = &project.config.private_assets else {
        println!(
            "check-leaks: nothing to do: {} has no `private_assets`, so the game has no              private files",
            project::FILE
        );
        return 0;
    };
    match check_leaks::run(&project.root, private) {
        Ok(passed) => u8::from(!passed),
        Err(e) => {
            eprintln!("check-leaks: {e}");
            1
        }
    }
}

/// `check-skills [<dir>] [--tickets <dir>]`, from the folder `cwd`: every
/// problem of the skill pack in `<dir>` (`skills`, or else
/// `.claude/skills`), with its file and line, the ids its skills wait for
/// checked against the tickets in `--tickets`' folder when given. The exit
/// code is 0 when there is none, 1 when there are, 2 for wrong arguments.
fn check_skills(cwd: &Path, args: &[String], command: &str) -> u8 {
    let wrong = |e: &str| {
        eprintln!("check-skills: {e}");
        eprintln!("usage: {command} check-skills [<dir>] [--tickets <dir>]");
        2
    };
    let mut dir = None;
    let mut tickets = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--tickets" => match rest.next() {
                Some(value) => tickets = Some(cwd.join(value)),
                None => return wrong("--tickets needs a folder"),
            },
            flag if flag.starts_with("--") => return wrong(&format!("unknown option {flag}")),
            _ if dir.is_none() => dir = Some(arg.clone()),
            _ => return wrong("one folder, not two"),
        }
    }
    let dir = dir.unwrap_or_else(|| {
        if cwd.join(skills::PACK).is_dir() {
            skills::PACK.to_owned()
        } else {
            catalog::SKILLS.to_owned()
        }
    });
    let folder = cwd.join(&dir);
    if !folder.is_dir() {
        return wrong(&format!("no folder {dir} here"));
    }
    let against = match skills::Against::this_shuyi(tickets.as_deref()) {
        Ok(against) => against,
        Err(e) => return wrong(&e),
    };
    let pack = match skills::Pack::read(&folder) {
        Ok(pack) => pack,
        Err(e) => {
            eprintln!("check-skills: {e}");
            return 1;
        }
    };
    let problems = skills::check(&pack, &against);
    let dir = dir.replace('\\', "/");
    let dir = dir.trim_end_matches('/');
    for problem in &problems {
        eprintln!("{dir}/{problem}");
    }
    if against.open_tickets.is_none() {
        println!(
            "check-skills: the ids in `waits_for` weren't checked: --tickets names the open \
             tickets"
        );
    }
    if problems.is_empty() {
        println!("check-skills: {} skill(s) in {dir}: OK", pack.skills.len());
        0
    } else {
        eprintln!("check-skills: {} problem(s) in {dir}", problems.len());
        1
    }
}

/// Prints what a language pack lacks, and its screen text too long for
/// its place. None of it is a failure: the exit code is 0 unless the game's languages don't load (1)
/// or there is no such pack (2).
fn lang_status(project: &Project, args: &[String], game: &dyn GameTools) -> u8 {
    let (code, options) = match lang_status::parse_args(args) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("lang-status: {e}");
            eprintln!(
                "usage: {} lang-status <code> [--only ui|data|dialogue] [--file <dlg>]",
                project.config.command()
            );
            return 2;
        }
    };
    let lang = match game.lang() {
        Ok(lang) => lang,
        Err(e) => {
            eprintln!("lang-status: {e}");
            return 1;
        }
    };
    // The screen text is measured as the game's atlas draws it.
    let widths = match game.font_atlas() {
        Some(Ok(atlas)) => shuyi_assets::font::CellWidths::of(&atlas),
        _ => shuyi_assets::font::CellWidths::NARROW,
    };
    match lang_status::report(&lang.lang, &lang.variants, &widths, &code, &options) {
        Ok(report) => {
            print!("{report}");
            0
        }
        Err(e) => {
            eprintln!("lang-status: {e}");
            2
        }
    }
}

/// `font-atlas`'s flag for an atlas without the game's text.
const NO_TEXT: &str = "--no-text";

/// `font-atlas`'s option naming the wide font.
const WIDE: &str = "--wide";

/// `font-atlas`'s option naming the font's bold face.
const BOLD: &str = "--bold";

/// `args` (paths), each relative one made relative to `project`'s root
/// rather than the working folder, for the game's tool program, which runs
/// there.
fn from_the_root(project: &Project, args: &[String]) -> Vec<String> {
    let Ok(here) = std::env::current_dir() else {
        return args.to_vec();
    };
    if here == project.root {
        return args.to_vec();
    }
    let moved = |arg: &String| {
        let path = Path::new(arg);
        if arg.starts_with('-') || path.is_absolute() {
            arg.clone()
        } else {
            here.join(path).to_string_lossy().into_owned()
        }
    };
    args.iter().map(moved).collect()
}

/// `font-atlas`: with the game's tools, the atlas keeps the characters its
/// text uses too; without them (or with `--no-text`), the ranges and the
/// required glyphs only. `--wide [<set>=]<font>` adds a wide font, once
/// per set; `--bold <font>` the font's bold face, once.
fn font_atlas(project: &Project, args: &[String], game: Option<&dyn GameTools>) -> Outcome {
    let rules = project.part(&project.config.font_atlas, "font_atlas")?;
    let command = project.config.command();
    let no_text = args.iter().any(|a| a == NO_TEXT);
    let mut rest: Vec<&String> = Vec::new();
    let mut wides: Vec<font_atlas::WideFont> = Vec::new();
    let mut bold: Option<PathBuf> = None;
    let mut words = args.iter().filter(|a| *a != NO_TEXT);
    let mut usage = false;
    while let Some(word) = words.next() {
        if word == BOLD {
            match words.next() {
                Some(path) if bold.is_none() => bold = Some(PathBuf::from(path)),
                _ => usage = true,
            }
        } else if word == WIDE {
            let wide = words.next().map(|arg| font_atlas::WideFont::parse(arg));
            match wide {
                Some(wide) if !wides.iter().any(|w| w.set == wide.set) => wides.push(wide),
                _ => usage = true,
            }
        } else {
            rest.push(word);
        }
    }
    let Some((out_dir, fonts @ [_, ..])) = rest.split_last().filter(|_| !usage) else {
        eprintln!(
            "usage: {command} font-atlas [{NO_TEXT}] [{WIDE} [<set>=]<wide.bdf>]... \
             [{BOLD} <bold.bdf>] <font.bdf>... <out-dir> (one {WIDE} a set)"
        );
        return Ok(2);
    };
    let fonts: Vec<PathBuf> = fonts.iter().map(PathBuf::from).collect();
    let chars = if let Some(game) = game.filter(|_| !no_text) {
        match game.lang() {
            Ok(lang) => font_atlas::AtlasChars::of_lang(&lang.lang, &rules.required_glyphs),
            Err(e) => {
                eprintln!("font-atlas: the game's text doesn't load: {e}");
                eprintln!("font-atlas: {NO_TEXT} remakes the atlas without the text");
                return Ok(1);
            }
        }
    } else {
        let why = if no_text {
            NO_TEXT.to_owned()
        } else {
            format!("{} names no game tool program (`game`)", project::FILE)
        };
        println!(
            "font-atlas: keeping the ranges and the required glyphs only, not the text's \
             characters: {why}"
        );
        let none = shuyi_assets::lang::Lang::default();
        font_atlas::AtlasChars::of_lang(&none, &rules.required_glyphs)
    };
    let mut chars = chars.with_wide(&rules.wide_glyphs);
    for (set, glyphs) in &rules.wide_set_glyphs {
        chars = chars.with_wide_set(Some(set), glyphs);
    }
    let options = font_atlas::RunOptions {
        rules: rules.clone(),
        command: command.to_owned(),
        fonts,
        wides,
        out_dir: PathBuf::from(out_dir),
        chars,
        bold,
    };
    Ok(match font_atlas::run(&options) {
        Ok(summary) => {
            println!("{summary}");
            0
        }
        Err(e) => {
            eprintln!("font-atlas: {e}");
            1
        }
    })
}

fn app_info(project: &Project, args: &[String]) -> Outcome {
    let part = project.part(&project.config.app, "app")?;
    let command = project.config.command();
    let Ok(check) = app_info::parse_args(args) else {
        eprintln!("usage: {command} app-info [--check]");
        return Ok(2);
    };
    Ok(match app_info::run(part, &project.root, command, check) {
        Ok(summary) => {
            println!("{summary}");
            0
        }
        Err(e) => {
            eprintln!("app-info: {e}");
            1
        }
    })
}

/// `corners`: in this program if it has the `corners` feature, else in the
/// game's tool program if the project names one, else an error saying how
/// to turn it on.
fn corners(project: &Project, args: &[String], game: Option<&dyn GameTools>) -> u8 {
    #[cfg(feature = "corners")]
    {
        let _ = game;
        corners::main(project.config.command(), args)
    }
    #[cfg(not(feature = "corners"))]
    {
        if game.is_none() && project.config.game.is_some() {
            return game::run_in_game_program(project, "corners", &from_the_root(project, args));
        }
        eprintln!(
            "corners: this program is built without shuyi-cli's `corners` feature: turn it \
             on in the game's dependency on shuyi-cli (features = [\"corners\"])"
        );
        1
    }
}

fn glyph_tiles(project: &Project, args: &[String]) -> Outcome {
    let rules = project.part(&project.config.glyph_tiles, "glyph_tiles")?;
    if !args.is_empty() {
        eprintln!("usage: {} glyph-tiles", project.config.command());
        return Ok(2);
    }
    Ok(match glyph_tiles::run(rules, &project.root) {
        Ok(summary) => {
            println!("{summary}");
            0
        }
        Err(e) => {
            eprintln!("glyph-tiles: {e}");
            1
        }
    })
}

fn frame_png(project: &Project, args: &[String], game: &dyn GameTools) -> u8 {
    let usage = || {
        frame_png::usage(
            project.config.command(),
            game.frame_options(),
            game.frame_notes(),
        )
    };
    if args.iter().any(|a| a == "--help") {
        println!("{}", usage());
        return 0;
    }
    let kept = ["--preview", "--shot", "--shots"];
    let parsed = match args {
        [only] if only == "--preview" => frame_png::preview::options(project, game.frame_options()),
        [only] if only == "--shots" => return frame_png_shots(project, game),
        [flag, name] if flag == "--shot" => {
            frame_png::kept::shot_options(project, name, game.frame_options())
        }
        _ if args.iter().any(|a| kept.contains(&a.as_str())) => Err(
            "--preview and --shots take no other argument, and --shot only the shot's name"
                .to_owned(),
        ),
        _ => frame_png::parse_args(args, game.frame_options()),
    };
    let options = match parsed {
        Ok(options) => options,
        Err(e) => {
            eprintln!("{e}\n\n{}", usage());
            return 2;
        }
    };
    frame_png_write(project, &options, game)
}

/// `frame-png --shots`: writes every shot of `project`'s `shots` part, each
/// with its summary, then fails on each file of `shots/` no shot names,
/// which it leaves.
fn frame_png_shots(project: &Project, game: &dyn GameTools) -> u8 {
    if project.config.shots.is_empty() {
        eprintln!("frame-png: {} has no `shots`", project::FILE);
        return 2;
    }
    for name in project.config.shots.keys() {
        let options = match frame_png::kept::shot_options(project, name, game.frame_options()) {
            Ok(options) => options,
            Err(e) => {
                eprintln!("frame-png: {e}");
                return 2;
            }
        };
        let code = frame_png_write(project, &options, game);
        if code != 0 {
            return code;
        }
    }
    match frame_png::kept::orphans(project) {
        Ok(found) if found.is_empty() => 0,
        Ok(found) => {
            for orphan in found {
                eprintln!("frame-png: {}", frame_png::kept::orphan_problem(&orphan));
            }
            1
        }
        Err(e) => {
            eprintln!("frame-png: {e}");
            1
        }
    }
}

/// Writes what `options` ask of `game`, printing its summary, with the
/// exit code: that of the target's problem ([`contract::codes::exit_code`]),
/// or 1 when the frame isn't written.
fn frame_png_write(project: &Project, options: &frame_png::Options, game: &dyn GameTools) -> u8 {
    let target = match options
        .target
        .as_deref()
        .map(|id| contract::target::profile(&project.config, &project.root, id))
    {
        None => None,
        Some(Ok(found)) => Some(found.profile),
        Some(Err((code, e))) => {
            eprintln!("{}", contract::codes::said("frame-png", code.0, &e, None));
            return contract::codes::exit_code(Some(code.0));
        }
    };
    match frame_png::run(&project.root, options, game, target.as_ref()) {
        Ok(summary) => {
            println!("{summary}");
            0
        }
        Err(e) => {
            eprintln!("frame-png: {e}");
            1
        }
    }
}

/// The `cargo` to run: the `CARGO` cargo sets when it runs us, else
/// `cargo` from the `PATH`.
pub(crate) fn cargo() -> std::ffi::OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

fn web(project: &Project, args: &[String]) -> Outcome {
    let rules = project.part(&project.config.web, "web")?;
    let options = match web::parse_args(rules, project.config.command(), args) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("{e}");
            return Ok(2);
        }
    };
    let game = match &project.config.notices {
        Some(notices) => notices::game_texts(&project.root, notices),
        None => Ok(Vec::new()),
    };
    let result = game.and_then(|game| web::run(rules, &project.root, &options, &game));
    Ok(match result {
        Ok(summary) => {
            println!("{summary}");
            0
        }
        Err(e) => {
            eprintln!("web: {e}");
            1
        }
    })
}

fn private_assets(project: &Project, args: &[String]) -> Outcome {
    let rules = project.part(&project.config.private_assets, "private_assets")?;
    let command = project.config.command();
    let mode = match private_assets::parse_args(rules, command, args) {
        Ok(mode) => mode,
        Err(e) => {
            eprintln!("{e}");
            return Ok(2);
        }
    };
    Ok(
        match private_assets::run(rules, command, &project.root, &rules.url, mode) {
            Ok(summary) => {
                println!("{summary}");
                0
            }
            Err(e) => {
                eprintln!("private-assets: {e}");
                1
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use std::fs;

    use shuyi_assets::lang::Lang;

    use super::*;
    use crate::contract::fake::Fake;

    /// A 4 × 4 font of `?`, `A` and `Ж`.
    const FONT: &str = "STARTFONT 2.1\nFONTBOUNDINGBOX 4 4 0 0\n\
        STARTCHAR q\nENCODING 63\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n\
        STARTCHAR A\nENCODING 65\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n\
        STARTCHAR zhe\nENCODING 1046\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\nENDFONT\n";

    #[test]
    fn font_atlas_keeps_the_characters_the_games_text_uses() {
        let dir = std::env::temp_dir().join(format!("shuyi-font-game-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("f.bdf"), FONT).unwrap();
        let project = Project {
            root: dir.clone(),
            config: project::Config::parse(r#"(font_atlas: (required_glyphs: "?"))"#).unwrap(),
        };
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let args = [path("f.bdf"), path("out")];
        let english = [("a.one".to_owned(), "\u{416}A".to_owned())];
        let game = Fake {
            lang: Ok(Lang::new(english.into(), std::collections::BTreeMap::new())),
            ..Fake::default()
        };
        let atlas = || fs::read_to_string(dir.join("out/atlas.ron")).unwrap();
        assert_eq!(font_atlas(&project, &args, Some(&game)), Ok(0));
        assert!(atlas().contains('\u{416}'), "{}", atlas());
        // Without the text, the ranges and the required glyphs only.
        let no_text = [NO_TEXT.to_owned(), path("f.bdf"), path("out")];
        assert_eq!(font_atlas(&project, &no_text, Some(&game)), Ok(0));
        assert!(!atlas().contains('\u{416}'), "{}", atlas());
        // A text that doesn't load fails, before anything is written.
        let broken = Fake {
            lang: Err("lang/en/ui.ron: bad".to_owned()),
            ..Fake::default()
        };
        assert_eq!(font_atlas(&project, &args, Some(&broken)), Ok(1));
        // `--wide` names one font a set, never two, and never none.
        let words = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        let twice = [words(&[WIDE, "w.bdf", WIDE, "v.bdf"]), args.to_vec()].concat();
        let set_twice = [words(&[WIDE, "ja=w.bdf", WIDE, "ja=v.bdf"]), args.to_vec()].concat();
        let none = [args.to_vec(), words(&[WIDE])].concat();
        for wrong in [twice, set_twice, none] {
            assert_eq!(
                font_atlas(&project, &wrong, Some(&game)),
                Ok(2),
                "{wrong:?}"
            );
        }
        // Run from another folder than the root, a relative path is made
        // absolute for the tool program, which runs in the root.
        assert_eq!(from_the_root(&project, &args), args);
        let here = std::env::current_dir().unwrap().join("f.bdf");
        let relative = ["f.bdf".to_owned(), NO_TEXT.to_owned()];
        assert_eq!(
            from_the_root(&project, &relative),
            [here.to_string_lossy().into_owned(), NO_TEXT.to_owned()]
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
