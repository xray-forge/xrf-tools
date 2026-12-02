use xrf_error::XrfResult;

use crate::file::config_file::ConfigFile;

/// Source of a tree's configs, kept from game start: `system.ltx`, resolved once, and other configs by path under
/// `configs`, resolved the same way, as `pSettings` and `ini_file` read them.
pub trait ConfigSource {
  /// `configs\system.ltx`.
  fn get_system(&self) -> &ConfigFile;

  /// Reads the config at `path` under `configs`, such as `alife.ltx` or `misc\simulation.ltx`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree lacks it or it does not resolve.
  fn read_file(&self, path: &str) -> XrfResult<ConfigFile>;
}
