use std::fmt;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_ltx::LtxValue;

use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::load::definition_names::DefinitionNames;
use crate::read::definition_field_issue::DefinitionFieldIssue;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_reference_use::DefinitionReferenceUse;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_field::DefinitionEntryField;
use crate::tree::definition_key::DefinitionKey;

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
    // No file holds the fields, so their issues keep only the path.
    let location: DefinitionLocation = DefinitionLocation {
      file: Arc::from(""),
      line: 1,
    };
    let key: DefinitionKey = DefinitionKey {
      kind: String::new(),
      name: String::new(),
    };
    let mut entry: DefinitionEntry = DefinitionEntry::new(0, location.clone());

    for (path, value) in &self.fields {
      entry.set(
        0,
        path.clone(),
        DefinitionEntryField {
          value: value.clone(),
          location: location.clone(),
        },
      );
    }

    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut references: Vec<DefinitionReferenceUse> = Vec::new();
    let part: Option<T> = DefinitionReader::read_definition(&key, &entry, None, &mut issues, &mut references);
    let mut problems: Vec<DefinitionFieldIssue> = issues
      .iter()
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
