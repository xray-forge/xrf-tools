use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `export-shaders [directory]`; the shaders go under the tree when no directory is named.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameExportShadersArguments {
  /// Directory for the `.wgsl` files, by default `gamedata\shaders\xrf` under the tree. The game reads a file at the
  /// same path under the tree's `shaders\xrf` in place of the compiled shader.
  #[arg(value_name = "DIRECTORY")]
  pub directory: Option<PathBuf>,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
