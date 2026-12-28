use std::path::PathBuf;

use clap::Args;

/// Arguments of `export-docs <directory>`, which reads no tree.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameExportDocsArguments {
  /// Directory for the pages. An earlier export there is replaced, and its stale pages are removed.
  #[arg(value_name = "DIRECTORY")]
  pub directory: PathBuf,
  /// Writes even if the directory holds Markdown pages no export wrote, replacing those of the same names and leaving
  /// the others. Without it, such a page stops the run before anything is written.
  #[arg(long)]
  pub force: bool,
}
