use std::path::PathBuf;

use crate::launch::game_tree_options::GameTreeOptions;

/// Console lines run against games with no window, renderer, audio, settings or endpoint (`console`), the run ending at
/// `quit`, at the input's end or at the first line that fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameConsolePlan {
  /// The tree its games are started on.
  pub tree: GameTreeOptions,
  /// File of the lines; `None` for standard input.
  pub file: Option<PathBuf>,
  /// Directory the run's saves are kept in; `None` for a run that keeps none.
  pub saves: Option<PathBuf>,
  /// Whether the run is a development one, running the development commands.
  pub is_development: bool,
}
