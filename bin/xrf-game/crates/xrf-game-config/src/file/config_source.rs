use xrf_error::{XrfError, XrfResult};

use crate::file::config_file::ConfigFile;

/// Source of a tree's configs, as `pSettings` and `ini_file` read them.
///
/// `system.ltx` is resolved once, and other configs are read by path under `configs`.
pub trait ConfigSource: Send + Sync {
  /// `configs\system.ltx`.
  fn get_system(&self) -> &ConfigFile;

  /// Reads the config at `path` under `configs`, such as `alife.ltx` or `misc\simulation.ltx`.
  ///
  /// # Errors
  ///
  /// Returns `XrfError::NotFound` when the tree lacks the config, and another error when it does not resolve.
  fn read_file(&self, path: &str) -> XrfResult<ConfigFile>;

  /// Reads the first of `paths` that the tree has, for a config that trees keep in different places, such as
  /// `misc\simulation.ltx` and xrf-engine's `managers\simulation\simulation.ltx`.
  ///
  /// One that exists but does not resolve ends the search, so a broken file is never skipped.
  ///
  /// # Errors
  ///
  /// Returns the error of the first existing path when it does not resolve, or `XrfError::NotFound` with every path.
  fn read_first(&self, paths: &[&str]) -> XrfResult<ConfigFile> {
    for path in paths {
      match self.read_file(path) {
        Err(XrfError::NotFound { .. }) => continue,
        read => return read,
      }
    }

    Err(XrfError::not_found(format!(
      "the tree holds none of {}",
      paths.join(", ")
    )))
  }
}
