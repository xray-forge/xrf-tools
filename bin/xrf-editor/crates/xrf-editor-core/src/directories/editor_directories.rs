use std::path::PathBuf;

use xrf_cache::AppCache;
use xrf_directories::{DataCache, DataDirectories};

/// Directories the application writes to, each as a list of candidates, best first.
///
/// Application data goes to `appdata` beside the executable when that is writable, else to the local data directory.
pub struct EditorDirectories {
  data: DataDirectories,
}

impl EditorDirectories {
  /// Name of the directory for application data: logs, preferences, caches, and files tools keep for the user.
  pub const APP_DATA_DIRECTORY: &'static str = DataDirectories::APP_DATA_DIRECTORY;

  /// Name of the directory for tool output, beside the executable or in the local data directory.
  pub const OUTPUT_DIRECTORY: &'static str = "target";

  /// Name of the logs directory within the application data.
  pub const LOGS_DIRECTORY: &'static str = DataDirectories::LOGS_DIRECTORY;

  /// Name of the backend's preferences file within the application data.
  pub const PREFERENCES_FILE: &'static str = "preferences.json";

  /// Creates the directories over `local_data`, the application's local data directory, if it has one.
  pub fn new(local_data: Option<PathBuf>) -> Self {
    Self {
      data: DataDirectories::new(local_data),
    }
  }

  /// Creates the directories of the bundle `identifier`. The local data directory is resolved as Tauri resolves it, so
  /// this works before Tauri runs.
  pub fn for_identifier(identifier: &str) -> Self {
    Self {
      data: DataDirectories::for_identifier(identifier),
    }
  }

  /// Returns the application data directories, best first: `appdata` beside the executable when writable, then the
  /// local data directory.
  pub fn get_app_data_directories(&self) -> Vec<PathBuf> {
    self.data.get_app_data_directories()
  }

  /// Returns the logs directories, best first.
  pub fn get_logs_directories(&self) -> Vec<PathBuf> {
    self.data.get_logs_directories()
  }

  /// Returns the default tool output directories, best first: `target` beside the executable when writable, then in the
  /// local data directory.
  pub fn get_output_directories(&self) -> Vec<PathBuf> {
    Self::order_output_directories(
      DataDirectories::get_writable_executable_directory(),
      self.data.get_local_data().map(PathBuf::from),
    )
  }

  /// Returns the first application data directory with a Unicode path, which a page can address.
  pub fn get_app_data_root(&self) -> Option<String> {
    Self::find_first_unicode_path(self.get_app_data_directories())
  }

  /// Returns the first default output directory with a Unicode path, which a page can address.
  pub fn get_output_root(&self) -> Option<String> {
    Self::find_first_unicode_path(self.get_output_directories())
  }

  /// Returns the preferences file in the best application data directory.
  pub fn get_preferences_file(&self) -> Option<PathBuf> {
    self
      .get_app_data_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(Self::PREFERENCES_FILE))
  }

  /// Returns the cache directory, `cache/editor` in the best application data directory.
  pub fn get_cache_root(&self) -> Option<PathBuf> {
    self
      .get_app_data_directories()
      .into_iter()
      .next()
      .map(|directory| directory.join(DataCache::Editor.get_path()))
  }

  /// Returns the caches over the cache directory only, so pruning never touches saved files, logs or exports. It is
  /// `None` without a data directory.
  pub fn get_cache(&self) -> Option<AppCache> {
    self.get_cache_root().map(AppCache::new)
  }

  /// Returns the first of `directories` with a Unicode path, which a page can address unchanged.
  pub(super) fn find_first_unicode_path(directories: Vec<PathBuf>) -> Option<String> {
    directories
      .into_iter()
      .find_map(|directory| directory.into_os_string().into_string().ok())
  }

  pub(super) fn order_output_directories(executable: Option<PathBuf>, local_data: Option<PathBuf>) -> Vec<PathBuf> {
    executable
      .into_iter()
      .chain(local_data)
      .map(|directory| directory.join(Self::OUTPUT_DIRECTORY))
      .collect()
  }
}
