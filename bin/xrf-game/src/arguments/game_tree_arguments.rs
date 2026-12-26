use std::path::PathBuf;

use clap::Args;

/// Arguments of every verb that reads a game tree: its root, and whether caches are used.
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GameTreeArguments {
  /// X-Ray game tree root: an installation with packed archives, or a loose `gamedata`. Without it the tree is the
  /// directory holding the executable.
  #[arg(long)]
  pub root: Option<PathBuf>,
  /// Derives everything from the tree again: nothing is read from or written to the game's caches, whatever the
  /// settings say, as a test reading only the tree wants.
  #[arg(long)]
  pub no_cache: bool,
}
