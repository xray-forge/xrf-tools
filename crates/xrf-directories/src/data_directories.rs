use std::env;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::install_layout::InstallLayout;

/// Application data directories: `appdata` beside the executable when writable, else the local data directory. Each
/// kind is a list of candidates, best first.
pub struct DataDirectories {
  /// Application's local data directory, used when `appdata` is not writable.
  local_data: Option<PathBuf>,
}

impl DataDirectories {
  /// Directory beside the executable for the application's logs, settings and caches.
  pub const APP_DATA_DIRECTORY: &'static str = "appdata";

  /// Logs directory inside the application data, shared by applications sharing an `appdata`.
  pub const LOGS_DIRECTORY: &'static str = "logs";

  /// Creates directories over `local_data`, the local data directory when there is one.
  pub fn new(local_data: Option<PathBuf>) -> Self {
    Self { local_data }
  }

  /// Creates directories for the application bundle `identifier`, such as `com.xrf.editor`, using the system's local
  /// data directory.
  pub fn for_identifier(identifier: &str) -> Self {
    Self::new(Self::locate_local_data().map(|directory| directory.join(identifier)))
  }

  /// Returns the application data directories, best first: `appdata` beside the executable when writable, then local
  /// data.
  pub fn get_app_data_directories(&self) -> Vec<PathBuf> {
    Self::order_app_data_directories(Self::get_writable_executable_directory(), self.local_data.clone())
  }

  /// Returns the logs directories, best first.
  pub fn get_logs_directories(&self) -> Vec<PathBuf> {
    self
      .get_app_data_directories()
      .into_iter()
      .map(|directory| directory.join(Self::LOGS_DIRECTORY))
      .collect()
  }

  /// Returns the local data directory, if the system has one.
  pub fn get_local_data(&self) -> Option<&Path> {
    self.local_data.as_deref()
  }

  /// Returns the executable's directory when writable. Probed once per run, so concurrent callers agree on the result.
  pub fn get_writable_executable_directory() -> Option<PathBuf> {
    static WRITABLE: OnceLock<Option<PathBuf>> = OnceLock::new();

    WRITABLE
      .get_or_init(|| {
        InstallLayout::locate_executable()
          .map(|layout| layout.get_root().to_path_buf())
          .filter(|directory| Self::is_writable(directory))
      })
      .clone()
  }

  pub(crate) fn order_app_data_directories(executable: Option<PathBuf>, local_data: Option<PathBuf>) -> Vec<PathBuf> {
    executable
      .map(|directory| directory.join(Self::APP_DATA_DIRECTORY))
      .into_iter()
      .chain(local_data)
      .collect()
  }

  /// Returns the system's local data directory: `%LOCALAPPDATA%` on Windows, `~/Library/Application Support` on macOS,
  /// and `$XDG_DATA_HOME`, else `~/.local/share`, elsewhere.
  pub(crate) fn locate_local_data() -> Option<PathBuf> {
    #[cfg(windows)]
    let local_data: Option<PathBuf> = Self::absolute(env::var_os("LOCALAPPDATA").map(PathBuf::from));

    #[cfg(target_os = "macos")]
    let local_data: Option<PathBuf> =
      Self::absolute(env::home_dir()).map(|home| home.join("Library").join("Application Support"));

    #[cfg(not(any(windows, target_os = "macos")))]
    let local_data: Option<PathBuf> = Self::absolute(env::var_os("XDG_DATA_HOME").map(PathBuf::from))
      .or_else(|| Self::absolute(env::home_dir()).map(|home| home.join(".local").join("share")));

    local_data
  }

  /// Returns `path` when it is absolute. The XDG base directory specification has a relative value ignored, and an unset
  /// variable read as empty is no directory at all.
  pub(crate) fn absolute(path: Option<PathBuf>) -> Option<PathBuf> {
    path.filter(|path| path.is_absolute())
  }

  /// Returns whether `directory` accepts a file, by writing and removing a probe file.
  fn is_writable(directory: &Path) -> bool {
    let probe: PathBuf = directory.join(format!(".xrf-write-probe-{}", std::process::id()));

    match xrf_fs::write(&probe, []) {
      Ok(()) => {
        let _ = xrf_fs::remove_file(&probe);

        true
      }
      Err(_) => false,
    }
  }
}
