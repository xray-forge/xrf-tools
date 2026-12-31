use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `import-xray-definitions <directory>`: the directory written to, and the tree
/// whose configs, sounds, spawn and models are read.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameImportXrayDefinitionsArguments {
  /// Directory for the definition files, such as the tree's `definitions`, which the game reads.
  #[arg(value_name = "DIRECTORY")]
  pub directory: PathBuf,
  /// Replaces existing definition files, including any edits made to them, and every file with rules for
  /// sounds. With `--models`, replaces existing models and their definitions too.
  #[arg(long)]
  pub force: bool,
  /// Writes the models even when the tree written to has some, which then needs `--force` too. DIRECTORY must be named
  /// `definitions`.
  #[arg(long, conflicts_with = "no_models")]
  pub models: bool,
  /// Writes no models, so the game draws the X-Ray ones.
  #[arg(long)]
  pub no_models: bool,
  /// Spawn whose levels, objects and patrols are read, needed when the tree has several: the name of a file in
  /// `spawns`, without its extension.
  #[arg(long, value_name = "NAME")]
  pub spawn: Option<String>,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
