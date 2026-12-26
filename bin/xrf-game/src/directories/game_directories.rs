use std::path::PathBuf;
use std::thread;

use xrf_cache::{AppCache, AppCachePolicy};
use xrf_directories::{DataCache, DataDirectories};

/// Directories the game writes to: `appdata` beside the executable when writable, as X-Ray does, else local data.
///
/// The desktop app shares `appdata`. Both write logs to `appdata/logs/`, but the game's caches are apart in
/// `cache/game/`, since each app prunes its own.
pub struct GameDirectories {
  data: DataDirectories,
}

impl GameDirectories {
  /// Bundle identifier naming the local data directory, after the tools' `com.xrf.editor`.
  pub const IDENTIFIER: &'static str = "com.xrf.game";

  /// Settings file name.
  pub const SETTINGS_FILE: &'static str = "settings.ltx";

  /// Directory of the bridge's captures.
  pub const CAPTURES_DIRECTORY: &'static str = "captures";

  /// Directory of the player's screenshots, apart from captures.
  pub const SCREENSHOTS_DIRECTORY: &'static str = "screenshots";
  pub const SAVES_DIRECTORY: &'static str = "saves";

  /// Directory of crash reports, with one directory per crash.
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

  /// Returns own file directories, best first: writable `appdata` beside the executable, then local data.
  pub fn get_own_directories(&self) -> Vec<PathBuf> {
    self.data.get_app_data_directories()
  }

  /// Returns log directories, best first, shared with the desktop app.
  pub fn get_logs_directories(&self) -> Vec<PathBuf> {
    self.data.get_logs_directories()
  }

  /// Returns the caches' directory, `cache/game` in the best own directory, if any.
  pub fn get_cache_root(&self) -> Option<PathBuf> {
    self
      .get_own_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(DataCache::Game.get_path()))
  }

  /// Returns caches over [`Self::get_cache_root`] only, since pruning removes files there; `None` without that
  /// directory.
  pub fn get_cache(&self) -> Option<AppCache> {
    self.get_cache_root().map(AppCache::new)
  }

  /// Returns the caches of the run's derived data ([`Self::get_cache`]) when `is_caching`. With `None`, every load
  /// derives its data again.
  pub fn open_cache(&self, is_caching: bool) -> Option<AppCache> {
    if !is_caching {
      log::info!("Caching is off: every load derives its data from the tree again");

      return None;
    }

    self.get_cache()
  }

  /// Removes unused entries from the game's caches, once a day. It runs on a separate thread, since listing every entry
  /// takes longer as the caches grow.
  pub fn prune_cache(&self) {
    let Some(cache) = self.get_cache() else {
      return;
    };

    if let Err(error) = thread::Builder::new()
      .name(String::from("xrf-cache-prune"))
      .spawn(move || cache.prune_if_due(AppCachePolicy::default()))
    {
      log::warn!("The game's caches were not pruned: {error}");
    }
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

  /// Returns the saves directory in the best own directory, if any.
  pub fn get_saves_directory(&self) -> Option<PathBuf> {
    // todo: Keep saves where each system keeps them, Windows' Saved Games directory and macOS's Application Support,
    //  one directory per profile, keeping `appdata` for development runs.
    self
      .get_own_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(Self::SAVES_DIRECTORY))
  }

  /// Returns the crash report directory in the best own directory, if any.
  pub fn get_crashes_directory(&self) -> Option<PathBuf> {
    self
      .get_own_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(Self::CRASHES_DIRECTORY))
  }

  /// Returns the directory of the attach file, which is the best own directory, if any.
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
}
