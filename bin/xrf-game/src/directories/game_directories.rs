use std::path::PathBuf;

use xrf_cache::AppCache;
use xrf_directories::DataDirectories;

/// Game write locations: own files under `appdata/xrf-game/` beside the executable when writable, else local data, crash
/// reports among them; logs in `appdata/logs/`, shared with the desktop app.
pub struct GameDirectories {
  data: DataDirectories,
}

impl GameDirectories {
  /// Bundle identifier naming the local data directory, after the tools' `com.xrf.editor`.
  pub const IDENTIFIER: &'static str = "com.xrf.game";

  /// Game folder within `appdata`, apart from the desktop app's.
  pub const FOLDER: &'static str = "xrf-game";

  /// Settings file name.
  pub const SETTINGS_FILE: &'static str = "settings.ltx";

  /// Cache folder, holding the renderer's pipeline cache among others.
  pub const CACHE_DIRECTORY: &'static str = "cache";

  /// Bridge capture folder.
  pub const CAPTURES_DIRECTORY: &'static str = "captures";

  /// Player screenshot folder, apart from captures.
  pub const SCREENSHOTS_DIRECTORY: &'static str = "screenshots";

  /// Crash report folder, one folder of its own per crash.
  pub const CRASHES_DIRECTORY: &'static str = "crashes";

  /// Creates the game's directories, using the system local data directory for its identifier.
  pub fn for_game() -> Self {
    Self {
      data: DataDirectories::for_identifier(Self::IDENTIFIER),
    }
  }

  /// Creates directories over `local_data`, for tests.
  pub fn new(local_data: Option<PathBuf>) -> Self {
    Self {
      data: DataDirectories::new(local_data),
    }
  }

  /// Returns own file directories, best first: writable `appdata/xrf-game` beside the executable, then local data.
  pub fn get_own_directories(&self) -> Vec<PathBuf> {
    Self::order_own_directories(
      DataDirectories::get_writable_executable_directory(),
      self.data.get_local_data().map(PathBuf::from),
    )
  }

  /// Returns log directories, best first, shared with the desktop app.
  pub fn get_logs_directories(&self) -> Vec<PathBuf> {
    self.data.get_logs_directories()
  }

  /// Returns caches over the best own directory's `cache` folder only, since pruning removes files there; `None`
  /// without an own directory.
  pub fn get_cache(&self) -> Option<AppCache> {
    self
      .get_own_directories()
      .into_iter()
      .next()
      .map(|directory| AppCache::new(directory.join(Self::CACHE_DIRECTORY)))
  }

  /// Returns the capture directory in the best own directory, if any.
  pub fn get_captures_directory(&self) -> Option<PathBuf> {
    self
      .get_own_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(Self::CAPTURES_DIRECTORY))
  }

  /// Returns the screenshot directory in the best own directory, if any.
  pub fn get_screenshots_directory(&self) -> Option<PathBuf> {
    self
      .get_own_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(Self::SCREENSHOTS_DIRECTORY))
  }

  /// Returns the crash report directory in the best own directory, if any.
  pub fn get_crashes_directory(&self) -> Option<PathBuf> {
    self
      .get_own_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(Self::CRASHES_DIRECTORY))
  }

  /// Returns the directory for the attach file, the best own directory, if any.
  pub fn get_attach_directory(&self) -> Option<PathBuf> {
    self.get_own_directories().into_iter().next()
  }

  /// Returns candidate settings files, best first; the first existing one is read.
  pub fn get_settings_files(&self) -> Vec<PathBuf> {
    self
      .get_own_directories()
      .into_iter()
      .map(|directory| directory.join(Self::SETTINGS_FILE))
      .collect()
  }

  pub(crate) fn order_own_directories(executable: Option<PathBuf>, local_data: Option<PathBuf>) -> Vec<PathBuf> {
    executable
      .map(|directory| directory.join(DataDirectories::APP_DATA_DIRECTORY).join(Self::FOLDER))
      .into_iter()
      .chain(local_data)
      .collect()
  }
}
