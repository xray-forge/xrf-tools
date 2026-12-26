use std::sync::Arc;

use xrf_editor_core::session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::scene::{SceneSpawnModels, SceneSpawnVisualsPart, SelectedScene};

/// Change event name for stale spawn models.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_SPAWN_MODELS_PART: &str = "sceneSpawnModels";

/// Spawn points of a scene drawn as their entities' models, found on first use.
///
/// Every visual's lookup and read is recorded, so a model added, removed or changed in the game data makes this part
/// stale and not the scene.
pub(crate) struct SceneSpawnModelsPart;

impl SessionPart for SceneSpawnModelsPart {
  type Value = Arc<SceneSpawnModels>;

  const NAME: &'static str = SCENE_SPAWN_MODELS_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<SceneSpawnVisualsPart>()];
}

impl SceneSpawnModelsPart {
  /// Returns the open scene's spawn models, read on first use and kept. `game` is a search of the scene's game data.
  pub(crate) fn get(current: &SessionSnapshot<SelectedScene>, game: &XraySearch) -> Arc<SceneSpawnModels> {
    current.parts.get_or_record::<Self>(game, |game| {
      Arc::new(SceneSpawnVisualsPart::with_reader(current, game, |reader| {
        SceneSpawnModels::read(current, reader)
      }))
    })
  }
}
