use xrf_definition::{DefinitionEntry, DefinitionIssue, DefinitionNames};
use xrf_game_expression::ExpressionScope;
use xrf_ltx::LtxValue;

use crate::read::definition_field_issue::DefinitionFieldIssue;
use crate::read::definition_fields::DefinitionFields;
use crate::read::definition_part::DefinitionPart;

/// Definition as it is written, to read again after the load with other values of its parameters. It keeps the order in
/// which its parts are written.
#[derive(Clone, Debug)]
pub struct DefinitionTemplate {
  entry: DefinitionEntry,
}

impl DefinitionTemplate {
  pub(crate) fn new(entry: DefinitionEntry) -> Self {
    Self { entry }
  }

  /// Returns the texts of the fields under `path`, each with the rest of its path. Lists and records are left out.
  pub fn list_texts<'t>(&'t self, path: &str) -> impl Iterator<Item = (&'t str, &'t str)> {
    self
      .entry
      .list_under(path)
      .filter_map(|(path, field)| match &field.value {
        LtxValue::Text(text) => Some((path, text.as_str())),
        LtxValue::List(_) | LtxValue::Record(_) => None,
      })
  }

  /// Returns the paths of its fields whose text `is_found` accepts.
  pub fn list_paths(&self, is_found: impl Fn(&str) -> bool) -> impl Iterator<Item = &str> {
    self
      .entry
      .list_fields()
      .filter(move |(_, field)| matches!(&field.value, LtxValue::Text(text) if is_found(text)))
      .map(|(path, _)| path)
  }

  /// Reads it into `T` with what is in `scope`. A definition it names must be one of `names`.
  ///
  /// # Errors
  ///
  /// Returns every problem found.
  pub fn read_in<T: DefinitionPart>(
    &self,
    names: &DefinitionNames,
    scope: ExpressionScope<'_>,
  ) -> Result<T, Vec<DefinitionFieldIssue>> {
    // What only warns is told once, as the definition is loaded.
    DefinitionFields::read_entry(&self.entry, names, Some(scope), false, DefinitionIssue::is_failure)
  }
}
