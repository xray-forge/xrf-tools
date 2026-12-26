use std::sync::Arc;

use xrf_editor_core::session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::scene::{SceneDrawnObjects, SelectedScene};

/// Change event name for stale drawn scene objects.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_DRAWN_OBJECTS_PART: &str = "sceneDrawnObjects";

/// Scene objects a scene draws, read once for both the page and the renderer.
///
/// Every `.object` lookup is recorded, so an `.object` added or removed makes this part and those read from it stale,
/// not the scene.
pub(crate) struct SceneDrawnObjectsPart;

impl SessionPart for SceneDrawnObjectsPart {
  type Value = Arc<SceneDrawnObjects>;

  const NAME: &'static str = SCENE_DRAWN_OBJECTS_PART;
}

impl SceneDrawnObjectsPart {
  /// Returns the open scene's drawn objects, read on first use and kept. `objects` is a search of the scene's objects
  /// roots.
  pub(crate) fn get(current: &SessionSnapshot<SelectedScene>, objects: &XraySearch) -> Arc<SceneDrawnObjects> {
    current
      .parts
      .get_or_record::<Self>(objects, |objects| Arc::new(SceneDrawnObjects::read(current, objects)))
  }
}
