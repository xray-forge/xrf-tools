use std::sync::Arc;

use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::render::ShownSources;
use crate::scene::{SceneRenderSource, SelectedScene};

/// The source each scene session is drawn from while anything draws it (`ShownSources`), so what one viewport
/// compiled the others draw. A clone holds the same sources.
#[derive(Clone, Default)]
pub struct ShownScenes {
  sources: ShownSources<SceneRenderSource>,
}

impl ShownScenes {
  /// The source drawing `scene`: the one drawing it already, else one following the session's source onto it, keeping
  /// the textures that one resolved, else a new one that reads nothing until the renderer asks
  /// (`ShownSources::get_source`).
  pub fn get_source(
    &self,
    scene: Arc<SessionSnapshot<SelectedScene>>,
    assets: &AssetMountState,
  ) -> Arc<SceneRenderSource> {
    self.sources.get_source(scene, |scene| {
      SceneRenderSource::new(scene, AssetMountState::clone(assets))
    })
  }

  /// The source a session is drawn from now, none where nothing draws it.
  pub fn find_source(&self, session_id: SessionId) -> Option<Arc<SceneRenderSource>> {
    self.sources.find_source(session_id)
  }

  /// Takes `source` as the one its session is drawn from from now on.
  pub fn set_source(&self, source: &Arc<SceneRenderSource>) {
    self.sources.set_source(source);
  }
}
