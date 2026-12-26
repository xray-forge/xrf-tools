use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// What `import-definitions <directory>` takes: where the definitions go, and the tree whose configs they are read
/// from.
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
