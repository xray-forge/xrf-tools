use std::collections::BTreeMap;

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigFile, ConfigSource};

/// Text configs: a `system.ltx` and files by path.
pub(crate) struct TextSource {
  system: ConfigFile,
  files: BTreeMap<String, String>,
}

impl TextSource {
  pub(crate) fn new(system: &str, files: &[(&str, &str)]) -> Self {
    Self {
      system: ConfigFile::parse("system.ltx", system).expect("the test system.ltx reads"),
      files: files
        .iter()
        .map(|(path, text)| (String::from(*path), String::from(*text)))
        .collect(),
    }
  }
}

impl ConfigSource for TextSource {
  fn get_system(&self) -> &ConfigFile {
    &self.system
  }

  fn read_file(&self, path: &str) -> XrfResult<ConfigFile> {
    let text: &String = self
      .files
      .get(path)
      .ok_or_else(|| XrfError::not_found(format!("no {path}")))?;

    ConfigFile::parse(path, text)
  }

  /// Parses `text`, refusing one with an include, which this source does not resolve.
  fn read_text(&self, name: &str, text: &str) -> XrfResult<ConfigFile> {
    let file: ConfigFile = ConfigFile::parse(name, text)?;

    if !file.get_ltx().get_included().is_empty() {
      return Err(XrfError::unsupported(format!(
        "'{name}' has includes, which text configs do not resolve"
      )));
    }

    Ok(file)
  }
}
