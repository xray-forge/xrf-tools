use std::sync::Arc;

use xrf_audio::AudioServer;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_presentation::{LevelAudio, LevelRenderSource};
use xrf_level_source::SelectedLevel;

use crate::render::ShownSources;

/// Render sources of the level sessions being drawn (`ShownSources`), and the audio every shown level plays through. A
/// clone shares the same sources.
#[derive(Clone)]
pub struct ShownLevels {
  sources: ShownSources<LevelRenderSource>,
  audio: LevelAudio,
}

impl ShownLevels {
  pub fn new(audio: AudioServer) -> Self {
    Self {
      sources: ShownSources::default(),
      audio: LevelAudio::new(audio),
    }
  }

  pub fn get_audio(&self) -> &LevelAudio {
    &self.audio
  }

  /// Creates a source drawing `level`, without the resolved textures of an earlier one.
  pub fn build_source(
    &self,
    level: Arc<SessionSnapshot<SelectedLevel>>,
    assets: &AssetMountState,
  ) -> LevelRenderSource {
    LevelRenderSource::new(level, Arc::clone(assets.get_host()), self.audio.clone())
  }

  /// Returns the source drawing `level`: the current one, one following the session's source with its resolved
  /// textures, or a new one.
  ///
  /// A new source may resolve the level's surfaces (`ShownSources::get_source`).
  pub fn get_source(
    &self,
    level: Arc<SessionSnapshot<SelectedLevel>>,
    assets: &AssetMountState,
  ) -> Arc<LevelRenderSource> {
    self.sources.get_source(level, |level| self.build_source(level, assets))
  }

  /// Returns the source a session is drawn from, or `None` when nothing draws it.
  pub fn find_source(&self, session_id: SessionId) -> Option<Arc<LevelRenderSource>> {
    self.sources.find_source(session_id)
  }

  /// Sets `source` as the one its session is drawn from.
  pub fn set_source(&self, source: &Arc<LevelRenderSource>) {
    self.sources.set_source(source);
  }
}
