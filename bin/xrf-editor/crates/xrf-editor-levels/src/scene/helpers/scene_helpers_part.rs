use std::sync::Arc;

use xrf_editor_core::session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::scene::{SceneHelpers, SceneSpawnModelsPart, SelectedScene};

/// Change event name for stale scene helpers.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_HELPERS_PART: &str = "sceneHelpers";

/// Helpers of a scene, built on first use from the parts already in memory and the spawn models.
///
/// The game data lookups and reads of the spawn models are recorded, so a model added, removed or changed makes this
/// part stale.
pub(crate) struct SceneHelpersPart;

impl SessionPart for SceneHelpersPart {
  type Value = Arc<SceneHelpers>;

  const NAME: &'static str = SCENE_HELPERS_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<SceneSpawnModelsPart>()];
}

impl SceneHelpersPart {
  /// Returns the open scene's helpers, built on first use and kept. `game` is a search of the scene's game data.
  pub(crate) fn get(current: &SessionSnapshot<SelectedScene>, game: &XraySearch) -> Arc<SceneHelpers> {
    current.parts.get_or_record::<Self>(game, |game| {
      Arc::new(SceneHelpers::read(current, &SceneSpawnModelsPart::get(current, game)))
    })
  }
}
