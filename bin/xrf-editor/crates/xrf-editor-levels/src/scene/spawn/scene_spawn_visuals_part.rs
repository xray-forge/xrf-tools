use std::sync::Arc;

use xrf_editor_core::session::{SessionPart, SessionSnapshot};
use xrf_level_source::{SpawnVisualReader, SpawnVisuals};
use xrf_material_xray_import::XrayTextureScope;
use xrf_vfs::XraySearch;

use crate::scene::SelectedScene;

/// Change event name for stale spawn visuals.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_SPAWN_VISUALS_PART: &str = "sceneSpawnVisuals";

/// Visuals of a scene's spawn points, or their read errors, read from its game data on first use and kept.
///
/// Each is packed once per scene and shared by drawing and object location, through the reader of
/// [`Self::with_reader`].
pub(crate) struct SceneSpawnVisualsPart;

impl SessionPart for SceneSpawnVisualsPart {
  type Value = Arc<SpawnVisuals>;

  const NAME: &'static str = SCENE_SPAWN_VISUALS_PART;

  // It is built empty and never reaches Rayon; each visual is read later into a pool-aware cell.
  const IS_POOLED: bool = false;

  fn carry(visuals: &Self::Value) -> Self::Value {
    Arc::new(visuals.as_ref().to_detached())
  }
}

impl SceneSpawnVisualsPart {
  /// Runs `read` with a reader of the open scene's spawn visuals. `game` is a search of the scene's game data.
  ///
  /// Textures resolve in the shared scope, as those of scene objects do, and every read is recorded as this part's
  /// inputs.
  pub(crate) fn with_reader<T>(
    current: &SessionSnapshot<SelectedScene>,
    game: &XraySearch,
    read: impl FnOnce(&SpawnVisualReader) -> T,
  ) -> T {
    let visuals: Arc<SpawnVisuals> = current.parts.get_or_init::<Self>(|| Arc::new(SpawnVisuals::new()));

    current.parts.record::<Self, T>(game, |game| {
      read(&SpawnVisualReader::new(
        visuals,
        game.clone(),
        XrayTextureScope::shared(),
      ))
    })
  }
}
