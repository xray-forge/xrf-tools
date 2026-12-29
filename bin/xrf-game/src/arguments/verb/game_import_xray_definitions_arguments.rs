use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `import-xray-definitions <directory>`: the directory written to, and the tree whose configs are read.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameImportXrayDefinitionsArguments {
  /// Directory for the definition files, such as the tree's `definitions`, which the game reads.
  #[arg(value_name = "DIRECTORY")]
  pub directory: PathBuf,
  /// Replaces existing definition files, including any edits made to them.
  #[arg(long)]
  pub force: bool,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
