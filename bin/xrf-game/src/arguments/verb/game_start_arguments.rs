use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_tree_arguments::GameTreeArguments;
use crate::arguments::game_window_arguments::GameWindowArguments;

/// What `start <spawn> [seed]` takes, its words as the console's `start` takes them.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameStartArguments {
  /// Spawn to start a new game from (`all` for `spawns\all.spawn`), by name; the level is the one its actor stands on.
  #[arg(value_name = "SPAWN")]
  pub spawn: String,
  /// Simulation seed, so the same seed starts the same game; without it a new one is made and logged.
  #[arg(value_name = "SEED")]
  pub seed: Option<u64>,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
  /// Recording file of the game, created anew: every command with its tick and a state digest each simulated second,
  /// until that game ends.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Starts the game paused at its first tick until `pause off`, the Pause key or `step`.
  #[arg(long)]
  pub paused: bool,
  /// Movement mode of every game the run starts, walking by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// The window, its control endpoint and its settings.
  #[command(flatten)]
  pub window: GameWindowArguments,
}
