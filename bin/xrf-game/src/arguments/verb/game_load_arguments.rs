use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_tree_arguments::GameTreeArguments;
use crate::arguments::game_window_arguments::GameWindowArguments;

/// What `load <file>` takes: the save's spawn and seed are its own, so it takes neither.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameLoadArguments {
  /// Save file to open the game from.
  #[arg(value_name = "FILE")]
  pub file: PathBuf,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
  /// Recording file of the game, created anew from the save opened: every command with its tick and a state digest
  /// each simulated second, until that game ends.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Opens the game paused at the save's tick until `pause off`, the Pause key or `step`.
  #[arg(long)]
  pub paused: bool,
  /// Movement mode of every game the run starts, walking by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// The window, its control endpoint and its settings.
  #[command(flatten)]
  pub window: GameWindowArguments,
}
