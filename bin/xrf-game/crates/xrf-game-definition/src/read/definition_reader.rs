use xrf_collections::{BTreeMap, BTreeSet};

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::read::definition_field::DefinitionField;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reference_use::DefinitionReferenceUse;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_bounds::DefinitionBounds;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_path_error::DefinitionPathError;
use crate::schema::definition_presence::DefinitionPresence;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_key::DefinitionKey;
use crate::tree::definition_text::DefinitionText;

/// Reads one definition's fields, from the part it stands at, into Rust types. What does not read is told as an issue
/// and the reading goes on, so a definition tells everything wrong with it at once.
pub struct DefinitionReader<'a> {
  key: &'a DefinitionKey,
  entry: &'a DefinitionEntry,
  /// The path of the part being read, empty at the definition itself.
  path: String,
  issues: &'a mut DefinitionIssues,
  references: &'a mut Vec<DefinitionReferenceUse>,
}

impl<'a> DefinitionReader<'a> {
  /// Reads `entry`, the definition `key`, into `T`, with every definition it names added to `references`; `None`
  /// where it did not read. A field `T` does not declare is a warning, as nothing reads it.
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

  /// Reads `field` of the part this reader stands at.
  pub fn read<T: DefinitionField>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    T::read(self, field)
  }

  /// Reads `field` as a part, whose own fields say what is missing.
  pub fn read_part<T: DefinitionPart>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    self.read_at(self.join(field.name))
  }

  /// Reads `field` as a numbered list of parts, in the order of their numbers; empty where it is left out.
  pub fn read_parts<T: DefinitionPart>(&mut self, field: &DefinitionFieldSchema) -> Option<Vec<T>> {
    let path: String = self.join(field.name);
    let numbers: BTreeSet<u32> = self.entry.list_numbers(&path);
    let records: Vec<Option<T>> = numbers
      .into_iter()
      .map(|number| self.read_at(format!("{path}.{number}")))
      .collect();

    records.into_iter().collect()
  }

  /// Returns whether the part holds `name`, as a value or as fields under it.
  pub(crate) fn has(&self, name: &str) -> bool {
    self.entry.holds(&self.join(name))
  }

  /// Reads `field` as one value, or as its default where it is left out.
  pub(crate) fn read_value<T: DefinitionValue>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    let path: String = self.join(field.name);

    if let Some(DefinitionText { text, location }) = self.entry.fields.get(&path) {
      return self.parse(text, field, &path, location);
    }

    if let DefinitionPresence::Default(text) = field.presence {
      // Checked as a written value is, so a default its own field refuses is told rather than losing the definition.
      return self.parse(text, field, &path, &self.entry.location);
    }

    // A part with fields written is where the missing one is looked for; the header stands for the definition's own.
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

  /// Reads `field` as values split by commas, empty where it is left out.
  pub(crate) fn read_values<T: DefinitionValue>(&mut self, field: &DefinitionFieldSchema) -> Option<Vec<T>> {
    let path: String = self.join(field.name);
    let Some(DefinitionText { text, location }) = self.entry.fields.get(&path) else {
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

  /// Reads `text`, written at `path`, as a value of `field` within its bounds, keeping the definition it names.
  fn parse<T: DefinitionValue>(
    &mut self,
    text: &str,
    field: &DefinitionFieldSchema,
    path: &str,
    location: &DefinitionLocation,
  ) -> Option<T> {
    let value: Result<T, String> = T::parse(text).and_then(|value| {
      // Compared as written: an `f32` nearest to 0.1 stands past a bound of 0.1. A vector's numbers each keep to them.
      let is_inside: bool = field.bounds == DefinitionBounds::UNBOUNDED
        || text
          .split(',')
          .all(|number| number.trim().parse().is_ok_and(|number| field.bounds.contains(number)));

      if is_inside {
        Ok(value)
      } else {
        let unit: String = field.unit.map(|unit| format!(" {unit}")).unwrap_or_default();

        Err(format!("is {text}, and takes a number {}{unit}", field.bounds))
      }
    });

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

  /// Tells every field written that `T` does not declare, once a name at its first line, and every one written in
  /// another shape.
  fn check_fields<T: DefinitionPart>(&mut self) {
    let mut told: BTreeMap<String, DefinitionIssue> = BTreeMap::new();

    for (path, DefinitionText { location, .. }) in &self.entry.fields {
      let issue: DefinitionIssue = match T::describe().check_path(path) {
        Ok(()) => continue,
        Err(DefinitionPathError::Misshapen { path, reason }) => {
          DefinitionIssue::of_field(location, self.key, &path, reason)
        }
        Err(DefinitionPathError::Unknown { path, closest }) => {
          let message: String = closest.map_or_else(
            || String::from("nothing reads it"),
            |closest| format!("nothing reads it; did you mean '{closest}'?"),
          );

          DefinitionIssue::of_field(location, self.key, &path, message).into_warning()
        }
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

  /// Returns the whole path of `name` in the part this reader stands at.
  fn join(&self, name: &str) -> String {
    if self.path.is_empty() {
      String::from(name)
    } else {
      format!("{}.{name}", self.path)
    }
  }
}
