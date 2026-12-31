use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_level_presentation::LevelRenderSource;
use xrf_level_source::{LevelEnvironment, LevelEnvironmentPart, SelectedLevel};
use xrf_session::SessionSnapshot;
use xrf_vfs::XrayVfsHost;

/// Open level that maps are drawn of.
#[derive(Clone)]
pub struct LevelMapSource {
  level: Arc<SessionSnapshot<SelectedLevel>>,
  vfs: Arc<XrayVfsHost>,
}

impl LevelMapSource {
  /// Creates the source of an open `level`, which reads the rest of it through `vfs`. Its session is shown nowhere else.
  pub(crate) fn new(level: Arc<SessionSnapshot<SelectedLevel>>, vfs: Arc<XrayVfsHost>) -> Self {
    Self { level, vfs }
  }

  pub fn get_level(&self) -> &Arc<SessionSnapshot<SelectedLevel>> {
    &self.level
  }

  /// Reads the weathers of the level's game.
  ///
  /// # Errors
  ///
  /// Returns an error when the game's configs cannot be read.
  pub(crate) fn read_environment(&self) -> XrfResult<Arc<LevelEnvironment>> {
    LevelEnvironmentPart::get(&self.level, &self.vfs.search(&self.level.roots)?)
  }

  /// Creates what the world shows of the level: silent, and without what only an editor's view draws.
  pub(crate) fn create_render_source(&self) -> LevelRenderSource {
    LevelRenderSource::new_silent(Arc::clone(&self.level), Arc::clone(&self.vfs))
      .without_ai_map()
      .without_helpers()
  }
}
