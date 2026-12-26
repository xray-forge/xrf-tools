use std::path::PathBuf;

use clap::Args;

/// Arguments of every verb that reads a game tree: its root, and whether caches are used.
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GameTreeArguments {
  /// Root of the X-Ray game tree: an installation with packed archives, or a loose `gamedata`. By default, the
  /// directory of the executable.
  #[arg(long)]
  pub root: Option<PathBuf>,
  /// Derives everything from the tree again. The game's caches are neither read nor written, whatever the settings say.
  #[arg(long)]
  pub no_cache: bool,
}
