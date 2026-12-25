use std::path::PathBuf;

use crate::launch::game_tree_options::GameTreeOptions;

/// What the command line asks of the build alone: written from what is compiled into it, with no game, log or crash
/// handler started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchAnswer {
  /// The help, or the game's description (`help`).
  Help {
    /// Whether the description is printed as JSON in place of the help.
    is_json: bool,
  },
  /// The shaders compiled into the game, as files (`export-shaders`).
  ExportShaders {
    /// Directory written to; `None` for the tree's `gamedata\shaders\xrf`.
    directory: Option<PathBuf>,
    /// The tree written under where no directory is named.
    tree: GameTreeOptions,
  },
  /// How to write each kind of definition, as files (`export-definition-docs`).
  ExportDefinitionDocs {
    /// Directory written to.
    directory: PathBuf,
  },
}
