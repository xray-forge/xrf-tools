use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// What `validate-configs` takes: the tree whose configs are checked, and how the report is printed.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameValidateConfigsArguments {
  /// Prints the report as JSON in place of lines
  #[arg(long)]
  pub json: bool,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
