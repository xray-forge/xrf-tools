use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_ltx::{Ltx, LtxResolution};

/// Configs from text: a `system.ltx` and files by path, sections' parents resolved as the tree's configs are, any other
/// path refused.
pub struct TextConfigSource {
  system: ConfigFile,
  files: HashMap<String, String>,
}

impl TextConfigSource {
  pub fn new(system: &str, files: &[(&str, &str)]) -> Self {
    Self {
      system: Self::resolve("system.ltx", system).expect("the test system.ltx reads"),
      files: files
        .iter()
        .map(|(path, text)| (String::from(*path), String::from(*text)))
        .collect(),
    }
  }

  /// Reads `text` as the file at `path`, its sections' parents resolved.
  ///
  /// # Errors
  ///
  /// Returns an error when the text does not parse or has an include.
  fn resolve(path: &str, text: &str) -> XrfResult<ConfigFile> {
    let ltx: Ltx = Ltx::read_from_str(text).and_then(Ltx::into_inherited)?;

    Ok(ConfigFile::of_resolution(path, Arc::new(LtxResolution::new_plain(ltx))))
  }
}

impl ConfigSource for TextConfigSource {
  fn get_system(&self) -> &ConfigFile {
    &self.system
  }

  fn read_file(&self, path: &str) -> XrfResult<ConfigFile> {
    let text: &String = self
      .files
      .get(path)
      .ok_or_else(|| XrfError::not_found(format!("no file '{path}'")))?;

    Self::resolve(path, text)
  }

  /// Reads `text` with its sections' parents resolved, refusing one with an include,
  /// which this source does not resolve.
  fn read_text(&self, name: &str, text: &str) -> XrfResult<ConfigFile> {
    Self::resolve(name, text)
  }
}
