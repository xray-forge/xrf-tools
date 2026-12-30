use std::path::PathBuf;

use clap::Args;

/// Arguments of `export-schemas <directory>`.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameExportSchemasArguments {
  /// Directory for the files, outside a tree's `definitions`, where the game would read them as definitions.
  #[arg(value_name = "DIRECTORY")]
  pub directory: PathBuf,
}
