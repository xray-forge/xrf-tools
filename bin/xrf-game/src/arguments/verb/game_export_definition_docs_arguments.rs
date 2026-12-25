use std::path::PathBuf;

use clap::Args;

/// What `export-definition-docs <directory>` takes: where the files go. It reads no tree.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameExportDefinitionDocsArguments {
  /// Directory the files are written to, over any of the same names: `index.md`, a page for each kind, and
  /// `templates` holding a template for each. Keep it out of a tree's `definitions`, where the game would read the
  /// templates as definitions.
  #[arg(value_name = "DIRECTORY")]
  pub directory: PathBuf,
}
