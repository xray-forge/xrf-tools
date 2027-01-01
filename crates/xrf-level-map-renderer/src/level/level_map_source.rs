use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_level_presentation::LevelRenderSource;
use xrf_level_source::{LevelConsoleDefaults, LevelEnvironmentPart, SelectedLevel};
use xrf_session::SessionSnapshot;
use xrf_vfs::XrayVfsHost;
use xrf_visual::SectorOutline;

use crate::annotations::LevelAnnotations;
use crate::level::{LevelMapVolume, LevelMapWeather};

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

  /// Returns the box around every sector of the level.
  ///
  /// # Errors
  ///
  /// Returns an error when the level has no geometry.
  pub fn get_volume(&self) -> XrfResult<LevelMapVolume> {
    SectorOutline::merge_bounds(&self.level.outlines)
      .as_ref()
      .map(LevelMapVolume::from)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "Level '{}' has no geometry to map",
          self.level.source.get_label()
        ))
      })
  }

  /// Returns the name of the weather cycle `asked` for, or by default the engine's map weather, else the cycle the
  /// level starts in.
  ///
  /// Returns `None` when nothing is asked for and the game has no such cycle that can play.
  ///
  /// # Errors
  ///
  /// Returns an error when the game's weathers cannot be read, or it has no cycle of the name asked for that can play.
  pub fn choose_weather(&self, asked: Option<&str>) -> XrfResult<Option<String>> {
    LevelMapWeather::choose(
      &*LevelEnvironmentPart::get(&self.level, &self.vfs.search(&self.level.roots)?)?,
      asked,
    )
  }

  /// Reads the lighting and exposure that the level's game ships in its console defaults.
  ///
  /// The settings of the installation's user are left out, so a map is the same on every machine.
  ///
  /// # Errors
  ///
  /// Returns an error when the defaults exist but cannot be read.
  pub(crate) fn read_console_defaults(&self) -> XrfResult<LevelConsoleDefaults> {
    LevelConsoleDefaults::read_shipped(&self.vfs.search(&self.level.roots)?)
  }

  /// Reads the level's objects as annotations of its maps.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's spawn or graph cannot be read.
  pub fn read_annotations(&self) -> XrfResult<LevelAnnotations> {
    LevelAnnotations::read(&self.level, &self.vfs.search(&self.level.roots)?)
  }

  /// Creates what the world shows of the level: silent, and without what only an editor's view draws.
  pub(crate) fn create_render_source(&self) -> LevelRenderSource {
    LevelRenderSource::new_silent(Arc::clone(&self.level), Arc::clone(&self.vfs))
      .without_ai_map()
      .without_helpers()
  }
}
