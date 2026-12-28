use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::game_spawn::game_spawn_options::GameSpawnOptions;

/// Request to build a game spawn from a gamedata root.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSpawnRequest {
  /// Root directory that holds `configs/game_levels.ltx`.
  pub gamedata: PathBuf,
  /// Directory of the levels' directories; `None` for `levels/` under `gamedata`.
  pub levels_root: Option<PathBuf>,
  /// Levels to build, by directory name; `None` for every listed level whose directory holds `level.ai`, `level.spawn`
  /// and `level.game`.
  pub levels: Option<Vec<String>>,
  /// Directory the spawn is written into; `None` for `spawns/` under `gamedata`.
  pub destination: Option<PathBuf>,
  /// Name of the spawn, written as `<name>.spawn`.
  pub name: String,
  pub options: GameSpawnOptions,
  /// Whether to replace an existing spawn of the same name, ignoring case. Otherwise the build fails before reading a
  /// level.
  pub is_forced: bool,
}

impl GameSpawnRequest {
  /// Directory of the levels' directories in a gamedata root.
  pub const LEVELS_DIRECTORY: &'static str = "levels";
  /// Directory of the spawns in a gamedata root.
  pub const SPAWNS_DIRECTORY: &'static str = "spawns";

  /// Returns the directory of the levels' directories.
  pub fn get_levels_root(&self) -> PathBuf {
    self
      .levels_root
      .clone()
      .unwrap_or_else(|| self.gamedata.join(Self::LEVELS_DIRECTORY))
  }

  /// Returns the path of the spawn file to write.
  pub fn get_spawn_path(&self) -> PathBuf {
    self
      .destination
      .as_deref()
      .map_or_else(|| self.gamedata.join(Self::SPAWNS_DIRECTORY), Path::to_path_buf)
      .join(format!("{}.spawn", self.name))
  }
}
