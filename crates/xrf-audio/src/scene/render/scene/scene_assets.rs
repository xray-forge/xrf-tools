use std::sync::Arc;

use crate::scene::host::audio_asset_source::AudioAssetSource;

/// Host's source of a scene's sounds, with its scope, so two scenes reading the same files share decoded sounds.
pub(crate) struct SceneAssets {
  pub(crate) scope: Arc<str>,
  pub(crate) source: Arc<dyn AudioAssetSource>,
}

impl SceneAssets {
  pub(crate) fn new(source: Arc<dyn AudioAssetSource>) -> Self {
    Self {
      scope: Arc::from(source.get_sound_scope()),
      source,
    }
  }
}
