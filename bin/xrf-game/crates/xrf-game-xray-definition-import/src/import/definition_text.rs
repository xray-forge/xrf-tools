use std::borrow::Borrow;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_definition::WrittenDefinition;
use xrf_ltx::Ltx;

use crate::import::definition_import_file::DefinitionImportFile;

/// Definition file under construction.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionText {
  /// Path under a tree's `definitions`.
  path: String,
  text: String,
  /// Names of the definitions, in the order added.
  names: Vec<String>,
  /// Values the game would refuse, each a line naming the file.
  issues: Vec<String>,
}

impl DefinitionText {
  pub(crate) fn new(path: impl Into<String>) -> Self {
    Self {
      path: path.into(),
      text: String::new(),
      names: Vec::new(),
      issues: Vec::new(),
    }
  }

  /// Creates the file at `path` of `definitions`, by the names they take.
  pub(crate) fn of_definitions(
    path: impl Into<String>,
    definitions: &BTreeMap<impl Borrow<str>, WrittenDefinition>,
  ) -> Self {
    let mut text: Self = Self::new(path);

    for (name, definition) in definitions {
      text.push(name.borrow(), definition);
    }

    text
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.names.is_empty()
  }

  /// Lists the names of the added definitions.
  pub(crate) fn list_names(&self) -> impl Iterator<Item = &str> {
    self.names.iter().map(String::as_str)
  }

  /// Adds `definition` under `name`.
  pub(crate) fn push(&mut self, name: &str, definition: &WrittenDefinition) {
    self.names.push(String::from(name));
    definition.write(name, &mut self.text);
    self.issues.extend(
      definition
        .get_issues()
        .iter()
        .map(|issue| format!("{}: [{}] {issue}", self.path, definition.get_header(name))),
    );
  }

  /// Returns the values the game would refuse among the added definitions.
  pub(crate) fn get_issues(&self) -> &[String] {
    &self.issues
  }

  /// Returns the file, with its text in the LTX formatter's layout.
  ///
  /// # Errors
  ///
  /// Returns an error when the formatter refuses the text.
  pub(crate) fn into_file(self) -> XrfResult<DefinitionImportFile> {
    Ok(DefinitionImportFile {
      path: self.path,
      definitions: self.names.len(),
      text: Ltx::format_from_str(&self.text)?,
    })
  }
}
