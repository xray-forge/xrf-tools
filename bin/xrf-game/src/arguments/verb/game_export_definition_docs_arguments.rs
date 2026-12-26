use std::path::PathBuf;

use clap::Args;

/// Arguments of `export-definition-docs <directory>`, which reads no tree.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameExportDefinitionDocsArguments {
  /// Directory for the files, which replace any of the same names: `index.md`, a page for each kind, and a template for
  /// each kind in `templates`. Do not use a tree's `definitions`, where the game would read the templates as
  /// definitions.
  #[arg(value_name = "DIRECTORY")]
  pub directory: PathBuf,
}
