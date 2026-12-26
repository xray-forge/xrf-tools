use serde::Serialize;
use xrf_engine_target::XrayEngineChoice;
use xrf_vfs::XrayRoots;

/// Game data a scene's textures and shaders are found in; without any, the scene still draws, with its textures
/// missing.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneGameData {
  /// Roots searched for textures and shaders, in search order; empty for a scene with no game data.
  pub roots: XrayRoots,
  /// Whether the game's configs resolve with the extended engine's DLTX patch dialect.
  pub is_dltx: bool,
  /// Engine the game's configs are read as, detected on `auto`.
  pub engine: XrayEngineChoice,
}
