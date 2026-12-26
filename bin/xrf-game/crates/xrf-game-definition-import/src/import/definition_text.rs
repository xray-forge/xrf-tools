use xrf_error::XrfResult;
use xrf_game_definition::WrittenDefinition;
use xrf_ltx::Ltx;

use crate::import::definition_import_file::DefinitionImportFile;

/// A definition file being written, a definition at a time.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionText {
  /// Where it goes, under a tree's `definitions`.
  path: &'static str,
  text: String,
  definitions: usize,
  /// What the game would not take of the definitions, each a line naming the file.
  issues: Vec<String>,
}

impl DefinitionText {
  pub(crate) const fn new(path: &'static str) -> Self {
    Self {
      path,
      text: String::new(),
      definitions: 0,
      issues: Vec::new(),
    }
  }

  /// Returns the name `section`'s definition takes: a dot would part it in two, so it is written as an underscore.
  pub(crate) fn get_name(section: &str) -> String {
    section.replace('.', "_")
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.definitions == 0
  }

  /// Adds `definition` as `name`.
  pub(crate) fn push(&mut self, name: &str, definition: &WrittenDefinition) {
    self.definitions += 1;
    definition.write(name, &mut self.text);
    self.issues.extend(
      definition
        .get_issues()
        .iter()
        .map(|issue| format!("{}: [{}] {issue}", self.path, definition.get_header(name))),
    );
  }

  /// Returns what the game would not take of what was added.
  pub(crate) fn get_issues(&self) -> &[String] {
    &self.issues
  }

  /// Returns the file, its text as the LTX formatter writes it.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back as it is.
  pub(crate) fn into_file(self) -> XrfResult<DefinitionImportFile> {
    Ok(DefinitionImportFile {
      path: String::from(self.path),
      definitions: self.definitions,
      text: Ltx::format_from_str(&self.text)?,
    })
  }
}
