use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `run-scenarios`: the files, the scenarios of them and the report's format.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameRunScenariosArguments {
  /// Files with the scenarios, outside the game tree. A directory gives every .ltx file in it, at any depth.
  #[arg(value_name = "PATH", required = true)]
  pub paths: Vec<PathBuf>,
  /// Runs only the scenario of this name. Repeatable, and run in this order. Without it, every scenario in name order.
  #[arg(long = "name", value_name = "NAME")]
  pub names: Vec<String>,
  /// Prints the reports as a JSON array instead of text.
  #[arg(long)]
  pub json: bool,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
