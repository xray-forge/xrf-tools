use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `import-definitions <directory>`: the directory written to, and the tree whose configs are read.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameImportDefinitionsArguments {
  /// Directory the definition files are written to, such as the tree's `definitions`, which the game reads.
  #[arg(value_name = "DIRECTORY")]
  pub directory: PathBuf,
  /// Replaces definition files already there, with whatever was edited in them
  #[arg(long)]
  pub force: bool,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
