use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_development_arguments::GameDevelopmentArguments;
use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `console [FILE|-]`: the lines, the tree of their games, the directory of saves and the run's level.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameConsoleArguments {
  /// File of console lines, one command on each; standard input when absent or `-`.
  #[arg(value_name = "FILE")]
  pub file: Option<PathBuf>,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
  /// Directory for the run's saves. Without it, the run keeps no saves.
  #[arg(long, value_name = "DIR")]
  pub saves: Option<PathBuf>,
  /// The run's level, which the development commands need.
  #[command(flatten)]
  pub development: GameDevelopmentArguments,
}
