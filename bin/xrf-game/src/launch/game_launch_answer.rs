use std::path::PathBuf;

use crate::launch::game_tree_options::GameTreeOptions;

/// Command line request that the build answers by itself, with no game, log or crash handler started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchAnswer {
  /// Help text, or the game's description (`help`).
  Help {
    /// Whether to print the description as JSON instead of the help.
    is_json: bool,
  },
  /// Shaders compiled into the game, written as files (`export-shaders`).
  ExportShaders {
    /// Directory written to; `None` for the tree's `gamedata\shaders\xrf`.
    directory: Option<PathBuf>,
    /// Tree written under when no directory is named.
    tree: GameTreeOptions,
  },
  /// Reference of the game's interfaces, written as files (`export-docs`).
  ExportDocs {
    /// Directory written to.
    directory: PathBuf,
    /// Whether pages no export wrote may be there.
    is_forced: bool,
  },
}
