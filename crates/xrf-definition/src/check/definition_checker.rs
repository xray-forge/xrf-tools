use std::borrow::Cow;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_ltx::LtxValue;
use xrf_ltx_schema::{
  LtxSchema, LtxSchemaField, LtxSchemaFields, LtxSchemaMatch, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet,
  LtxSchemaType,
};
use xrf_text::EditDistance;

use crate::check::definition_path_error::DefinitionPathError;
use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_reference_use::DefinitionReferenceUse;
use crate::source::definition_syntax::DefinitionSyntax;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_field::DefinitionEntryField;

/// Checks the fields of one merged definition against the schema of its kind.
pub struct DefinitionChecker<'a> {
  schemas: &'a LtxSchemaSet,
  key: &'a DefinitionKey,
  entry: &'a DefinitionEntry,
  issues: &'a mut DefinitionIssues,
  references: Vec<DefinitionReferenceUse>,
}

impl<'a> DefinitionChecker<'a> {
  /// Checks `entry`, the definition `key`, adding every problem to `issues`. A field that no schema declares is a
  /// warning.
  ///
  /// Returns the references to other definitions, for
  /// [`DefinitionTree::check_references`](crate::DefinitionTree::check_references).
  pub fn check(
    schemas: &'a LtxSchemaSet,
    key: &'a DefinitionKey,
    entry: &'a DefinitionEntry,
    issues: &'a mut DefinitionIssues,
  ) -> Vec<DefinitionReferenceUse> {
    let Some(schema) = schemas.find_kind(&key.kind) else {
      // The schema may be lost with a file or a line that does not read, which is reported itself.
      if schemas.is_complete() {
        let kinds = schemas.list_kinds().map(|(kind, _)| kind);
        let advice: String = EditDistance::find_closest(&key.kind, kinds)
          .map(|closest| format!("; did you mean '{closest}'?"))
          .unwrap_or_default();

        issues.push(DefinitionIssue::of_definition(
          entry.get_location(),
          key,
          format!("no schema governs the kind '{}'{advice}", key.kind),
        ));
      }

      return Vec::new();
    };
    let mut checker: Self = Self {
      schemas,
      key,
      entry,
      issues,
      references: Vec::new(),
    };

    checker.check_paths(schema);
    checker.check_part(schema, "");

    checker.references
  }

  /// Reports each written field that the schema does not declare, or declares in another shape, once at its first line.
  fn check_paths(&mut self, schema: &'a LtxSchema) {
    let mut told: BTreeMap<String, DefinitionIssue> = BTreeMap::new();

    for (path, DefinitionEntryField { location, .. }) in self.entry.list_fields() {
      let Err(error) = self.check_path(schema, "", path) else {
        continue;
      };
      let issue: DefinitionIssue = DefinitionIssue::of_field(location, self.key, error.get_path(), error.describe());
      let issue: DefinitionIssue = match error {
        DefinitionPathError::Misshapen { .. } => issue,
        DefinitionPathError::Unknown { .. } => issue.into_warning(),
      };
      let first: &mut DefinitionIssue = told
        .entry(String::from(error.get_path()))
        .or_insert_with(|| issue.clone());

      if issue.location < first.location {
        *first = issue;
      }
    }

    for issue in told.into_values() {
      self.issues.push(issue);
    }
  }

  /// Checks that a value may stand at `path` inside the part at `base`, which `schema` describes.
  fn check_path(&self, schema: &'a LtxSchema, base: &str, path: &str) -> Result<(), DefinitionPathError> {
    let (name, rest) = Self::split_path(path);
    let whole: String = Self::join(base, name);
    let fields: LtxSchemaFields<'_> = self.join_fields(schema, base);
    let Some(field) = fields.find(name) else {
      // The word that picks further fields is reported itself, as missing or as no such word.
      return if fields.is_unpicked() {
        Ok(())
      } else {
        Err(DefinitionPathError::Unknown {
          path: whole,
          closest: EditDistance::find_closest(name, fields.iter().map(|(name, _)| name)).map(String::from),
        })
      };
    };

    match (self.schemas.resolve(&field.value), rest) {
      (
        LtxSchemaType::Scalar {
          scalar: LtxSchemaScalar::Any,
          ..
        },
        _,
      ) => Ok(()),
      (LtxSchemaType::Schema(_), None) => Err(DefinitionPathError::misshapen(
        whole,
        "holds fields of its own, not a value",
      )),
      (LtxSchemaType::Schema(_), Some(rest)) => self.check_part_path(&field.value, whole, Some(rest)),
      (LtxSchemaType::List { items, .. }, rest) => match (self.is_part(items), rest) {
        (true, Some(rest)) => {
          let (number, rest) = Self::split_path(rest);
          let record: String = Self::join(&whole, number);

          if !DefinitionEntry::is_numbered(number) {
            return Err(DefinitionPathError::misshapen(
              record,
              "is a record of a list, which is named by its number: write 1, 2, 3",
            ));
          }

          if rest.is_none() {
            return Err(DefinitionPathError::misshapen(
              whole,
              "is a list of records, each holding fields of its own, not a value",
            ));
          }

          self.check_part_path(items, record, rest)
        }
        (true, None) => Err(DefinitionPathError::misshapen(
          whole,
          "is a list of records, each numbered: write its fields under 1, 2, 3",
        )),
        (false, Some(_)) => Err(DefinitionPathError::misshapen(
          whole,
          "is a list on one line, split by commas",
        )),
        (false, None) => Ok(()),
      },
      (LtxSchemaType::Map { keys, values }, rest) => match (self.is_part(values), rest) {
        (true, Some(rest)) => {
          let (key, rest) = Self::split_path(rest);
          let part: String = Self::join(&whole, key);

          if DefinitionEntry::is_numbered(key) {
            return Err(DefinitionPathError::misshapen(
              part,
              "is a part under a name of its own, which is no number",
            ));
          }

          self.check_part_path(values, part, rest)
        }
        (true, None) => Err(DefinitionPathError::misshapen(
          whole,
          "holds parts, each under a name of its own, not a value",
        )),
        (false, None) if keys.is_some() => Err(DefinitionPathError::misshapen(
          whole,
          "holds values, each under the name of a definition, not one",
        )),
        (false, None) => Err(DefinitionPathError::misshapen(
          whole,
          "holds values, each under a name of its own, not one",
        )),
        // The name of a definition may have dots.
        (false, Some(rest)) if keys.is_none() && rest.contains('.') => Err(DefinitionPathError::misshapen(
          whole,
          "holds values, each under a name without a dot",
        )),
        (false, Some(_)) => Ok(()),
      },
      (_, Some(_)) => Err(DefinitionPathError::misshapen(
        whole,
        "holds one value, not fields of its own",
      )),
      (_, None) => Ok(()),
    }
  }

  /// Checks that a value may stand at `rest` inside the part at `path`, whose type is `value`.
  fn check_part_path(
    &self,
    value: &'a LtxSchemaType,
    path: String,
    rest: Option<&str>,
  ) -> Result<(), DefinitionPathError> {
    match (rest, self.schemas.find_part(value)) {
      (None, _) => Err(DefinitionPathError::misshapen(
        path,
        "holds fields of its own, not a value",
      )),
      (Some(rest), Some(part)) => self.check_path(part, &path, rest),
      // The schema's name is unknown, which is reported where it is written.
      (Some(_), None) => Ok(()),
    }
  }

  /// Checks the values of the part at `base`, which `schema` describes.
  fn check_part(&mut self, schema: &'a LtxSchema, base: &str) {
    let fields: LtxSchemaFields<'a> = self.join_fields(schema, base);

    for (name, field) in fields.iter() {
      self.check_field(field, &Self::join(base, name), base);
    }

    // Fields that a pattern or `*` describes are known only as they are met.
    for name in self.list_children(base) {
      if !fields.is_named(name)
        && let Some(field) = fields.find(name)
      {
        self.check_field(field, &Self::join(base, name), base);
      }
    }
  }

  /// Checks `field` at `path`, inside the part at `base`.
  fn check_field(&mut self, field: &'a LtxSchemaField, path: &str, base: &str) {
    let entry: &'a DefinitionEntry = self.entry;
    let is_required: bool = field.presence == LtxSchemaPresence::Required;

    match self.schemas.resolve(&field.value) {
      value @ LtxSchemaType::Schema(_) => {
        // A part left out still reports the fields it needs.
        if is_required || entry.holds(path) {
          self.check_part_at(value, path);
        }
      }
      // One written in another shape is reported by the check of the paths.
      _ if is_required && !entry.holds(path) => self.refuse_missing(path, base),
      LtxSchemaType::List {
        items,
        min_items,
        max_items,
      } if self.is_part(items) => {
        let numbers: BTreeSet<u32> = entry.list_numbers(path);

        if !numbers.is_empty()
          && let Err(message) = LtxSchemaSet::check_count(numbers.len(), *min_items, *max_items)
        {
          self.refuse(entry.locate(path), path, message);
        }

        for number in numbers {
          self.check_part_at(items, &format!("{path}.{number}"));
        }
      }
      LtxSchemaType::Map { keys, values } if self.is_part(values) => {
        for name in entry.list_names(path) {
          let part: String = Self::join(path, name);

          self.check_key(keys.as_deref(), name, &part, entry.locate(&part));
          self.check_part_at(values, &part);
        }
      }
      LtxSchemaType::Map { keys, values } => {
        for (name, written) in entry.list_under(path) {
          let path: String = Self::join(path, name);

          self.check_key(keys.as_deref(), name, &path, &written.location);
          self.check_line(values, written, &path);
        }
      }
      value => {
        if let Some(written) = entry.get_field(path) {
          self.check_line(value, written, path);
        }
      }
    }
  }

  /// Checks the part at `path`, whose type is `value`.
  fn check_part_at(&mut self, value: &'a LtxSchemaType, path: &str) {
    if let Some(part) = self.schemas.find_part(value) {
      self.check_part(part, path);
    }
  }

  /// Checks `name`, under which a map holds what is at `path`.
  fn check_key(&mut self, keys: Option<&'a LtxSchemaType>, name: &str, path: &str, location: &DefinitionLocation) {
    if let Some(keys) = keys {
      self.take(self.schemas.check_text(keys, name), path, location);
    }
  }

  /// Checks `written`, the whole line at `path`, as a `value`.
  fn check_line(&mut self, value: &'a LtxSchemaType, written: &DefinitionEntryField, path: &str) {
    let DefinitionEntryField {
      value: written,
      location,
    } = written;
    let is_list: bool = match self.schemas.resolve(value) {
      LtxSchemaType::Scalar {
        scalar: LtxSchemaScalar::Any,
        ..
      } => return,
      LtxSchemaType::List { .. } | LtxSchemaType::Tuple(_) => true,
      _ => false,
    };

    if is_list {
      match DefinitionSyntax::split_texts(written) {
        Ok(texts) => {
          for checked in self.schemas.check_texts(value, &texts) {
            self.take(checked, path, location);
          }
        }
        Err(message) => self.refuse(location, path, message),
      }

      return;
    }

    let text: Result<Cow<'_, str>, String> = match written {
      LtxValue::Text(text) => Ok(Cow::Borrowed(text)),
      // A position or a colour may write its numbers in square brackets.
      _ if self.schemas.is_split(value) => {
        DefinitionSyntax::split_texts(written).map(|texts| Cow::Owned(texts.join(", ")))
      }
      _ => Err(String::from(
        "holds one value, not a list; a text that starts with a bracket takes quotes",
      )),
    };

    match text {
      Ok(text) => self.take(self.schemas.check_text(value, &text), path, location),
      Err(message) => self.refuse(location, path, message),
    }
  }

  /// Reports a text at `path` that is `checked` and refused, or keeps the reference it makes.
  fn take(&mut self, checked: Result<LtxSchemaMatch<'_>, String>, path: &str, location: &DefinitionLocation) {
    match checked {
      Ok(LtxSchemaMatch::Checked | LtxSchemaMatch::Unchecked) => {}
      Ok(LtxSchemaMatch::Reference { schema, name }) => match self.schemas.get_kind(schema) {
        Some(kind) => self.references.push(DefinitionReferenceUse {
          target: DefinitionKey {
            kind: String::from(kind),
            name: String::from(name),
          },
          key: self.key.clone(),
          path: String::from(path),
          location: location.clone(),
        }),
        // The kind may be lost with a line that does not read, which is reported itself.
        None if !self.schemas.is_complete() => {}
        None => self.refuse(
          location,
          path,
          format!("names a ${schema}, and definitions have none: that schema needs '@kind'"),
        ),
      },
      Ok(LtxSchemaMatch::Section { name }) => self.refuse(
        location,
        path,
        format!("names the section '{name}', and definitions have none: its schema needs a reference"),
      ),
      Err(message) => self.refuse(location, path, message),
    }
  }

  /// Reports the field at `path` as missing: at the patch that took it away, else at the first line of the part at
  /// `base`, else at the definition's header.
  fn refuse_missing(&mut self, path: &str, base: &str) {
    let entry: &'a DefinitionEntry = self.entry;

    if let Some(location) = entry.find_unset(path) {
      return self.refuse(location, path, "is missing, as this line takes it away");
    }

    let location: &DefinitionLocation = if base.is_empty() {
      entry.get_location()
    } else {
      entry.locate(base)
    };

    self.refuse(location, path, "is missing");
  }

  fn refuse(&mut self, location: &DefinitionLocation, path: &str, message: impl Into<String>) {
    self
      .issues
      .push(DefinitionIssue::of_field(location, self.key, path, message));
  }

  /// Returns the fields that the part at `base`, which `schema` describes, may have.
  fn join_fields(&self, schema: &'a LtxSchema, base: &str) -> LtxSchemaFields<'a> {
    self.schemas.join_fields(schema, |name| {
      let path: String = Self::join(base, name);

      match self.entry.get_field(&path).map(|written| &written.value) {
        Some(LtxValue::Text(text)) => Some(text.as_str()),
        Some(LtxValue::List(_) | LtxValue::Record(_)) => Some(""),
        None => self.entry.holds(&path).then_some(""),
      }
    })
  }

  /// Returns the names that something is written at, directly in the part at `base`.
  fn list_children(&self, base: &str) -> BTreeSet<&'a str> {
    let entry: &'a DefinitionEntry = self.entry;

    if base.is_empty() {
      entry.list_fields().map(|(path, _)| Self::split_path(path).0).collect()
    } else {
      entry
        .list_under(base)
        .map(|(path, _)| Self::split_path(path).0)
        .collect()
    }
  }

  fn is_part(&self, value: &LtxSchemaType) -> bool {
    matches!(self.schemas.resolve(value), LtxSchemaType::Schema(_))
  }

  /// Splits `path` into its first name and the rest.
  fn split_path(path: &str) -> (&str, Option<&str>) {
    path
      .split_once('.')
      .map_or((path, None), |(name, rest)| (name, Some(rest)))
  }

  fn join(base: &str, name: &str) -> String {
    if base.is_empty() {
      String::from(name)
    } else {
      format!("{base}.{name}")
    }
  }
}
