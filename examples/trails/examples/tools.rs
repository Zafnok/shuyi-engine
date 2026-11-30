//! The game's tool program: `cargo shuyi <command>` runs it (`shuyi.ron`'s
//! `game`) with the game's tools (`trails::tools::Tools`). Try `cargo shuyi
//! run --frames 30`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let tools = trails::tools::Tools::new(trails::game());
    ExitCode::from(shuyi_cli::prelude::main_with(
        std::env::args().skip(1),
        Some(&tools),
    ))
}
