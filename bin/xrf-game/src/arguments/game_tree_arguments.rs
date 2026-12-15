use std::path::PathBuf;

use clap::Args;

/// The game tree a run plays, as every verb reading one takes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GameTreeArguments {
  /// X-Ray game tree root: an installation with packed archives, or a loose `gamedata`. Without it the tree is the
  /// directory holding the executable.
  #[arg(long)]
  pub root: Option<PathBuf>,
}
