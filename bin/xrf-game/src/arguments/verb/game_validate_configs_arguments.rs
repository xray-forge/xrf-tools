use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `validate-configs`: the tree whose configs are checked, and the report's format.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameValidateConfigsArguments {
  /// Prints the report as JSON in place of lines
  #[arg(long)]
  pub json: bool,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
