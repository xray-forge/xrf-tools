use serde::{Deserialize, Serialize};
use xrf_engine_target::XrayEngineChoice;
use xrf_level_source::LevelSource;
use xrf_vfs::XrayRoots;

/// Request to open a compiled level.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelOpenRequest {
  pub source: LevelSource,
  /// Roots searched for the level and its textures.
  pub roots: XrayRoots,
  /// Whether the game's configs resolve with the extended engine's DLTX patch dialect.
  pub is_dltx: bool,
  /// Engine the game's configs, weather included, are read as, detected on `auto`.
  pub engine: XrayEngineChoice,
}
