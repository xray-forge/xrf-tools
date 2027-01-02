use std::fmt;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{
  DefinitionEntry, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionLocation, DefinitionNames,
  DefinitionReferenceUse,
};
use xrf_game_expression::ExpressionScope;
use xrf_ltx::LtxValue;

use crate::read::definition_field_issue::DefinitionFieldIssue;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reader::DefinitionReader;

/// Fields of a part as they are written, each by its whole path, such as `fire.rate`.
///
/// A part that keeps them ([`DefinitionReader::list_fields`]) can be read again after the load with some changed. They
/// do not keep the order in which they were written.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DefinitionFields {
  fields: BTreeMap<String, LtxValue>,
}

impl DefinitionFields {
  /// Sets the field at `path` to `text`, in place of what it holds. Whether it reads is known once
  /// [`read`](Self::read).
  pub fn set(&mut self, path: impl Into<String>, text: impl Into<String>) {
    self.fields.insert(path.into(), LtxValue::Text(text.into()));
  }

  /// Leaves out the field at `path`.
  pub fn remove(&mut self, path: &str) {
    self.fields.remove(path);
  }

  /// Sets every field of `other`, in place of what these hold at its path.
  pub fn merge(&mut self, other: &Self) {
    self
      .fields
      .extend(other.fields.iter().map(|(path, value)| (path.clone(), value.clone())));
  }

  /// Leaves out the fields that `T` does not declare. A load only warns of them, and [`read`](Self::read) refuses
  /// them.
  #[must_use]
  pub fn into_declared<T: DefinitionPart>(mut self) -> Self {
    let written: BTreeMap<String, LtxValue> = self.fields.clone();
    let find_text = |path: &str| -> Option<String> {
      match written.get(path)? {
        LtxValue::Text(text) => Some(text.clone()),
        _ => None,
      }
    };

    self
      .fields
      .retain(|path, _| T::describe().find_field(path, &find_text).is_ok());

    self
  }

  /// Returns whether a field is set at `path`.
  pub fn contains(&self, path: &str) -> bool {
    self.fields.contains_key(path)
  }

  /// Returns each field's path and value, by path.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &LtxValue)> {
    self.fields.iter().map(|(path, value)| (path.as_str(), value))
  }

  /// Reads the fields into `T` as a definition's are read, with their bounds and defaults. A definition they name must
  /// be one of `names`, and `T` must declare every field.
  ///
  /// # Errors
  ///
  /// Returns every problem found.
  pub fn read<T: DefinitionPart>(&self, names: &DefinitionNames) -> Result<T, Vec<DefinitionFieldIssue>> {
    self.read_scoped(names, None, false)
  }

  /// Reads the fields as [`read`](Self::read) does, with conditions and objects that name what is in `scope`.
  ///
  /// # Errors
  ///
  /// Returns every problem found.
  pub fn read_in<T: DefinitionPart>(
    &self,
    names: &DefinitionNames,
    scope: ExpressionScope<'_>,
  ) -> Result<T, Vec<DefinitionFieldIssue>> {
    self.read_scoped(names, Some(scope), false)
  }

  /// Reads the fields as [`read_in`](Self::read_in) does, those of a call when `is_call`, whose every value may be
  /// read.
  pub(crate) fn read_scoped<T: DefinitionPart>(
    &self,
    names: &DefinitionNames,
    scope: Option<ExpressionScope<'_>>,
    is_call: bool,
  ) -> Result<T, Vec<DefinitionFieldIssue>> {
    // No file holds the fields, so their issues keep only the path.
    let location: DefinitionLocation = DefinitionLocation {
      file: Arc::from(""),
      line: 1,
    };

    Self::read_entry(
      &DefinitionEntry::of_fields(&location, self.fields.clone()),
      names,
      scope,
      is_call,
      |_| true,
    )
  }

  /// Reads `entry` as [`read_scoped`](Self::read_scoped) reads fields, and returns those of its issues that `is_told`.
  pub(crate) fn read_entry<T: DefinitionPart>(
    entry: &DefinitionEntry,
    names: &DefinitionNames,
    scope: Option<ExpressionScope<'_>>,
    is_call: bool,
    is_told: impl Fn(&DefinitionIssue) -> bool,
  ) -> Result<T, Vec<DefinitionFieldIssue>> {
    let key: DefinitionKey = DefinitionKey {
      kind: String::new(),
      name: String::new(),
    };
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut references: Vec<DefinitionReferenceUse> = Vec::new();
    let part: Option<T> = DefinitionReader::read_definition(&key, entry, scope, is_call, &mut issues, &mut references);
    let mut problems: Vec<DefinitionFieldIssue> = issues
      .iter()
      .filter(|issue| is_told(issue))
      .map(|issue| DefinitionFieldIssue {
        path: issue.field.clone().unwrap_or_default(),
        message: issue.message.clone(),
      })
      .collect();

    problems.extend(references.into_iter().filter_map(|reference| {
      names
        .ensure_declared(&reference.target)
        .err()
        .map(|message| DefinitionFieldIssue {
          path: reference.path,
          message,
        })
    }));

    part.filter(|_| problems.is_empty()).ok_or(problems)
  }
}

impl FromIterator<(String, LtxValue)> for DefinitionFields {
  fn from_iter<I: IntoIterator<Item = (String, LtxValue)>>(fields: I) -> Self {
    Self {
      fields: fields.into_iter().collect(),
    }
  }
}

impl Display for DefinitionFields {
  /// Writes `rate = 570, modes = single`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    for (index, (path, value)) in self.iter().enumerate() {
      let separator: &str = if index == 0 { "" } else { ", " };

      write!(formatter, "{separator}{path} = {value}")?;
    }

    Ok(())
  }
}
