use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// What `export-shaders [directory]` takes: where the shaders go, under the tree unless named.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameExportShadersArguments {
  /// Directory the `.wgsl` files are written to, `gamedata\shaders\xrf` under the tree without one: the sources a file
  /// of the same path under the tree's `shaders\xrf` overrides.
  #[arg(value_name = "DIRECTORY")]
  pub directory: Option<PathBuf>,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
