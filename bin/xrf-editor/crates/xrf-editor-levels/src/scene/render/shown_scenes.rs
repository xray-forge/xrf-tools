use std::sync::Arc;

use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::render::ShownSources;
use crate::scene::{SceneRenderSource, SelectedScene};

/// Render sources of the scene sessions being drawn (`ShownSources`), so viewports share compiled models. A clone
/// shares the same sources.
#[derive(Clone, Default)]
pub struct ShownScenes {
  sources: ShownSources<SceneRenderSource>,
}

impl ShownScenes {
  /// Returns the source drawing `scene`: the current one, one following the session's source with its resolved
  /// textures, or a new one.
  ///
  /// A new source reads nothing until the renderer requests it (`ShownSources::get_source`).
  pub fn get_source(
    &self,
    scene: Arc<SessionSnapshot<SelectedScene>>,
    assets: &AssetMountState,
  ) -> Arc<SceneRenderSource> {
    self.sources.get_source(scene, |scene| {
      SceneRenderSource::new(scene, AssetMountState::clone(assets))
    })
  }

  /// Returns the source a session is drawn from, or `None` when nothing draws it.
  pub fn find_source(&self, session_id: SessionId) -> Option<Arc<SceneRenderSource>> {
    self.sources.find_source(session_id)
  }

  /// Sets `source` as the one its session is drawn from.
  pub fn set_source(&self, source: &Arc<SceneRenderSource>) {
    self.sources.set_source(source);
  }
}
