//! The game's tools, for the engine's `shuyi` (`cargo shuyi <command>`):
//! the engine's for a game on the short path (`BasicTools`: `frame-png`,
//! `lang-status`, `check` with the font atlas, the controls `check
//! --target` checks, and `bake`), with what its stage adds: a `--seed` for
//! the first run, `run` and `scene` with the board's scene ([`StageData`])
//! and the rules' events, `replay` (a `TickRecord` of the run's steps,
//! through the contract's `replay::ticks`), and its look on a one-bit
//! screen (`palette@onebit.ron`). `examples/tools.rs` is the tool program
//! that runs them; the tests use them too. A tick game has no bots yet, so
//! no `playtest`.

use serde::Serialize;
use shuyi::core::prelude::Pos;
use shuyi::prelude::*;
use shuyi_cli::prelude::BasicTools;

use crate::Own;
use crate::rules::{Outcome, Snake};
use crate::screens::{self, Stage, TERRAINS};

/// The game's tools: the engine's, with its stage's parts.
pub fn tools() -> BasicTools<UiAction, Own> {
    tools_of(crate::game())
}

/// The tools of `game`, a build of this one (a test's, with other files).
pub fn tools_of(game: BasicGame<UiAction, Own>) -> BasicTools<UiAction, Own> {
    BasicTools::new(game)
        .with_scene("grid map", |stage: &Stage| {
            let map = screens::scene(&stage.snake);
            (map.to_text(&TERRAINS), StageData::of(stage))
        })
        .with_events(|stage: &Stage| stage.events.as_slice())
        .with_seed(|own, seed| own.seed = seed)
        .with_replay(
            |own, seed| Snake::new(&own.board, own.tuning, seed),
            Snake::outcome,
        )
        .with_one_bit()
}

/// The data of the board's scene: what an agent asks of a run.
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct StageData {
    /// The snake's tiles.
    pub length: u32,
    /// The food eaten.
    pub score: u32,
    /// Whether the run has ended.
    pub over: bool,
    /// How it ended, once it has.
    pub outcome: Option<Outcome>,
    /// The steps the rules have run.
    pub step: u64,
    /// The snake's tiles, its head first.
    pub body: Vec<Pos>,
    /// The food, if the board has room for it.
    pub food: Option<Pos>,
    /// The steps between two moves now.
    pub period: u32,
    /// The seed the run's luck started from.
    pub seed: u64,
}

impl StageData {
    /// The data of `stage`'s run.
    pub fn of(stage: &Stage) -> Self {
        let snake = &stage.snake;
        Self {
            length: snake.length(),
            score: snake.score(),
            over: snake.outcome().is_some(),
            outcome: snake.outcome(),
            step: snake.steps(),
            body: snake.body().to_vec(),
            food: snake.food(),
            period: snake.period(),
            seed: stage.seed,
        }
    }
}
