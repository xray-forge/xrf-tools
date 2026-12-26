use serde::{Deserialize, Serialize};
use xrf_engine_target::XrayEngineChoice;
use xrf_vfs::XrayRoots;

use crate::scene::SceneSource;

/// Request to open a Level Editor scene.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneOpenRequest {
  pub source: SceneSource,
  /// Directories searched for the scene objects' `.object` files, in search order. By default, `objects` beside the
  /// directory holding the `.level`.
  pub objects_roots: Option<Vec<String>>,
  /// Roots searched for textures and shaders. By default, `gamedata` beside the `rawdata` holding the scene's `levels`,
  /// or no game data when it does not exist.
  pub game_roots: Option<XrayRoots>,
  /// Whether the game's configs resolve with the extended engine's DLTX patch dialect.
  pub is_dltx: bool,
  /// Engine the game's configs are read as, detected on `auto`.
  pub engine: XrayEngineChoice,
}
