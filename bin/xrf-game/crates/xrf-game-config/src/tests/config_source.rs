use std::collections::BTreeMap;

use xrf_error::{XrfError, XrfResult};

use crate::file::config_file::ConfigFile;
use crate::file::config_source::ConfigSource;

/// A source of configs given as text by path, missing ones not found.
struct Files {
  system: ConfigFile,
  files: BTreeMap<&'static str, &'static str>,
}

impl Files {
  /// Creates a source holding `files`, each a path and its text.
  fn new(files: &[(&'static str, &'static str)]) -> Self {
    Self {
      system: ConfigFile::parse("system.ltx", "").expect("reads"),
      files: files.iter().copied().collect(),
    }
  }
}

impl ConfigSource for Files {
  fn get_system(&self) -> &ConfigFile {
    &self.system
  }

  fn read_file(&self, path: &str) -> XrfResult<ConfigFile> {
    let text: &str = self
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

#[test]
fn reads_the_first_place_held_and_names_every_place_when_none_is() {
  let source: Files = Files::new(&[("managers\\simulation.ltx", "[a]\n")]);
  let file: ConfigFile = source
    .read_first(&["misc\\simulation.ltx", "managers\\simulation.ltx"])
    .expect("the second place is held");

  assert_eq!(file.get_path(), "managers\\simulation.ltx");

  let error: XrfError = source
    .read_first(&["misc\\simulation.ltx", "managers\\other.ltx"])
    .expect_err("neither is held");

  assert!(matches!(error, XrfError::NotFound { .. }));
  assert!(
    error.to_string().contains("misc\\simulation.ltx, managers\\other.ltx"),
    "{error}"
  );
}

#[test]
fn stops_at_a_held_place_that_does_not_resolve() {
  let source: Files = Files::new(&[("misc\\simulation.ltx", "[a\n"), ("managers\\simulation.ltx", "[a]\n")]);
  let error: XrfError = source
    .read_first(&["misc\\simulation.ltx", "managers\\simulation.ltx"])
    .expect_err("the broken first place is not passed over");

  assert!(!matches!(error, XrfError::NotFound { .. }), "{error}");
}
