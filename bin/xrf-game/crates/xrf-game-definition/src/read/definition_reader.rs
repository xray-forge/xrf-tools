use xrf_collections::{BTreeMap, BTreeSet};

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::read::definition_field::DefinitionField;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reference_use::DefinitionReferenceUse;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_path_error::DefinitionPathError;
use crate::schema::definition_presence::DefinitionPresence;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_key::DefinitionKey;
use crate::tree::definition_text::DefinitionText;

/// Reads the fields of one definition, or of a part of it, into Rust types.
///
/// A field that does not read is reported as an issue and reading continues, so all issues of a definition appear at
/// once.
pub struct DefinitionReader<'a> {
  key: &'a DefinitionKey,
  entry: &'a DefinitionEntry,
  /// Path of the part being read, empty at the definition itself.
  path: String,
  issues: &'a mut DefinitionIssues,
  references: &'a mut Vec<DefinitionReferenceUse>,
}

impl<'a> DefinitionReader<'a> {
  /// Reads `entry`, the definition `key`, into `T`, or returns `None` when it does not read.
  ///
  /// References to other definitions are added to `references`. A field `T` does not declare is a warning, and one
  /// written in another shape a failure.
  pub(crate) fn read_definition<T: DefinitionPart>(
    key: &'a DefinitionKey,
    entry: &'a DefinitionEntry,
    issues: &'a mut DefinitionIssues,
    references: &'a mut Vec<DefinitionReferenceUse>,
  ) -> Option<T> {
    let mut reader: Self = Self {
      key,
      entry,
      path: String::new(),
      issues,
      references,
    };

    reader.check_fields::<T>();

    T::read(&mut reader)
  }

  /// Reads `field` of the reader's current part.
  pub fn read<T: DefinitionField>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    T::read(self, field)
  }

  /// Reads `field` as a part, whose own fields report anything missing.
  pub fn read_part<T: DefinitionPart>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    self.read_at(self.join(field.name))
  }

  /// Reads `field` as a numbered list of parts, in the order of their numbers; empty when left out.
  pub fn read_parts<T: DefinitionPart>(&mut self, field: &DefinitionFieldSchema) -> Option<Vec<T>> {
    let path: String = self.join(field.name);
    let numbers: BTreeSet<u32> = self.entry.list_numbers(&path);
    let records: Vec<Option<T>> = numbers
      .into_iter()
      .map(|number| self.read_at(format!("{path}.{number}")))
      .collect();

    records.into_iter().collect()
  }

  /// Returns whether the part has `name`, as a value or as fields under it.
  pub(crate) fn has(&self, name: &str) -> bool {
    self.entry.holds(&self.join(name))
  }

  /// Reads `field` as one value, or as its default when left out.
  pub(crate) fn read_value<T: DefinitionValue>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    let path: String = self.join(field.name);

    if let Some(DefinitionText { text, location, .. }) = self.entry.fields.get(&path) {
      return self.parse(text, field, &path, location);
    }

    if let DefinitionPresence::Default(text) = field.presence {
      // Bounds are checked here too, so a default its own field refuses is reported.
      return self.parse(text, field, &path, &self.entry.location);
    }

    // A field missing from a part is reported at the part's first written line, otherwise at the definition's header.
    let location: DefinitionLocation = if self.path.is_empty() {
      self.entry.location.clone()
    } else {
      self.entry.locate(&self.path).clone()
    };

    self
      .issues
      .push(DefinitionIssue::of_field(&location, self.key, &path, "is missing"));

    None
  }

  /// Reads `field` as values split by commas, empty when left out.
  pub(crate) fn read_values<T: DefinitionValue>(&mut self, field: &DefinitionFieldSchema) -> Option<Vec<T>> {
    let path: String = self.join(field.name);
    let Some(DefinitionText { text, location, .. }) = self.entry.fields.get(&path) else {
      return Some(Vec::new());
    };
    let items: Vec<Option<T>> = DefinitionText::split_items(text)
      .into_iter()
      .map(|item| {
        if item.is_empty() {
          self.issues.push(DefinitionIssue::of_field(
            location,
            self.key,
            &path,
            "has a comma with nothing beside it",
          ));

          return None;
        }

        self.parse(item, field, &path, location)
      })
      .collect();

    items.into_iter().collect()
  }

  /// Reads the part at `path`.
  fn read_at<T: DefinitionPart>(&mut self, path: String) -> Option<T> {
    let mut reader: DefinitionReader<'_> = DefinitionReader {
      key: self.key,
      entry: self.entry,
      path,
      issues: self.issues,
      references: self.references,
    };

    T::read(&mut reader)
  }

  /// Reads `text`, written at `path`, as a value of `field` within its bounds, and records any definition it refers to.
  fn parse<T: DefinitionValue>(
    &mut self,
    text: &str,
    field: &DefinitionFieldSchema,
    path: &str,
    location: &DefinitionLocation,
  ) -> Option<T> {
    let value: Result<T, String> = T::parse(text).and_then(|value| field.check_bounds(text).map(|()| value));

    match value {
      Ok(value) => {
        if let Some(target) = value.get_reference() {
          self.references.push(DefinitionReferenceUse {
            target,
            key: self.key.clone(),
            path: String::from(path),
            location: location.clone(),
          });
        }

        Some(value)
      }
      Err(message) => {
        self
          .issues
          .push(DefinitionIssue::of_field(location, self.key, path, message));

        None
      }
    }
  }

  /// Reports each written field that `T` does not declare, or declares in another shape, once at its first line, and
  /// each single value written as a list.
  fn check_fields<T: DefinitionPart>(&mut self) {
    let mut told: BTreeMap<String, DefinitionIssue> = BTreeMap::new();

    for (
      path,
      DefinitionText {
        is_bracketed, location, ..
      },
    ) in &self.entry.fields
    {
      let error: DefinitionPathError = match T::describe().find_field(path) {
        // Read as text, the items of the brackets would silently become one value with commas.
        Ok(field) if *is_bracketed && !field.shape.is_split() => {
          self.issues.push(DefinitionIssue::of_field(
            location,
            self.key,
            path,
            "holds one value, which takes no square brackets",
          ));

          continue;
        }
        Ok(_) => continue,
        Err(error) => error,
      };
      let issue: DefinitionIssue = DefinitionIssue::of_field(location, self.key, error.get_path(), error.describe());
      let issue: DefinitionIssue = match error {
        DefinitionPathError::Misshapen { .. } => issue,
        DefinitionPathError::Unknown { .. } => issue.into_warning(),
      };

      let first: &mut DefinitionIssue = told
        .entry(issue.field.clone().unwrap_or_default())
        .or_insert_with(|| issue.clone());

      if issue.location < first.location {
        *first = issue;
      }
    }

    for issue in told.into_values() {
      self.issues.push(issue);
    }
  }

  /// Returns the whole path of `name` in the reader's current part.
  fn join(&self, name: &str) -> String {
    if self.path.is_empty() {
      String::from(name)
    } else {
      format!("{}.{name}", self.path)
    }
  }
}
