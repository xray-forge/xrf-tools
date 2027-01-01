use std::path::PathBuf;

use crate::launch::game_tree_options::GameTreeOptions;

/// Run of console lines against games with no window, renderer, audio, settings or endpoint (`console`). It ends at
/// `quit`, at the end of input, at the first line that fails, or once no one reads its answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameConsolePlan {
  /// Game tree of the games started.
  pub tree: GameTreeOptions,
  /// File of the lines; `None` for standard input.
  pub file: Option<PathBuf>,
  /// Directory of the run's saves; `None` for a run that keeps none.
  pub saves: Option<PathBuf>,
  /// Whether the run is a development one, which takes development commands.
  pub is_development: bool,
}
