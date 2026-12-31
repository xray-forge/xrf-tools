use std::path::PathBuf;

use crate::launch::game_model_import_mode::GameModelImportMode;
use crate::launch::game_tree_options::GameTreeOptions;

/// Definition files and models written from a tree's X-Ray files with no game
/// (`import-xray-definitions`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameImportXrayDefinitionsPlan {
  /// Tree whose configs, sounds, spawn and models are read.
  pub tree: GameTreeOptions,
  /// Directory of the definition files.
  pub directory: PathBuf,
  /// Name of the spawn whose levels, objects and patrols are read; `None` for the tree's only one.
  pub spawn: Option<String>,
  /// Whether existing files are replaced.
  pub is_forced: bool,
  /// Whether the tree's models and motion banks are written as glTF files too, in `models` beside [`Self::directory`].
  pub models: GameModelImportMode,
}
