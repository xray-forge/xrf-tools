use xrf_error::{XrfError, XrfResult};

use crate::file::config_file::ConfigFile;

/// Source of a tree's configs, kept from game start: `system.ltx`, resolved once, and other configs by path under
/// `configs`, resolved the same way, as `pSettings` and `ini_file` read them.
pub trait ConfigSource: Send + Sync {
  /// `configs\system.ltx`.
  fn get_system(&self) -> &ConfigFile;

  /// Reads the config at `path` under `configs`, such as `alife.ltx` or `misc\simulation.ltx`.
  ///
  /// # Errors
  ///
  /// Returns `XrfError::NotFound` when the tree lacks it, another error when it does not resolve.
  fn read_file(&self, path: &str) -> XrfResult<ConfigFile>;

  /// Reads `text`, held outside any config, such as a visual's user data, as X-Ray's `create_ini_file` does: standing
  /// in the config directory, so its includes resolve from there as a config's do, one that is not held adding
  /// nothing. `name` is what the file read is called by its issues; nothing is looked up by it.
  ///
  /// # Errors
  ///
  /// Returns an error when the text or a config it includes does not read, or when the source resolves no includes and
  /// the text has one.
  fn read_text(&self, name: &str, text: &str) -> XrfResult<ConfigFile>;

  /// Reads a config that trees keep in different places, such as Anomaly's `misc\simulation.ltx` and xrf-engine's
  /// `managers\simulation\simulation.ltx`, from the first of `paths` the tree holds; a held one that does not resolve
  /// ends the search, so a broken file is never hidden behind a missing one.
  ///
  /// # Errors
  ///
  /// Returns the first held place's error when it does not resolve, else `XrfError::NotFound` naming every place.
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
