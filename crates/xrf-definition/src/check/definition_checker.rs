use std::borrow::Cow;

use xrf_collections::BTreeMap;
use xrf_ltx::LtxValue;
use xrf_ltx_schema::{
  LtxSchema, LtxSchemaFields, LtxSchemaMatch, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet, LtxSchemaType,
};
use xrf_text::EditDistance;

use crate::check::definition_check::DefinitionCheck;
use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_reference_use::DefinitionReferenceUse;
use crate::source::definition_syntax::DefinitionSyntax;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_child::DefinitionEntryChild;
use crate::tree::definition_entry_field::DefinitionEntryField;

/// Checks the fields of one merged definition against the schema of its kind.
pub(crate) struct DefinitionChecker<'a> {
  schemas: &'a LtxSchemaSet,
  key: &'a DefinitionKey,
  entry: &'a DefinitionEntry,
  check: DefinitionCheck,
}

impl<'a> DefinitionChecker<'a> {
  /// Checks `entry`, the definition `key`, against `schema`, which governs its kind and is one of `schemas`. A field
  /// that no schema declares is a warning.
  pub(crate) fn check(
    schemas: &'a LtxSchemaSet,
    schema: &'a LtxSchema,
    key: &'a DefinitionKey,
    entry: &'a DefinitionEntry,
  ) -> DefinitionCheck {
    let mut checker: Self = Self {
      schemas,
      key,
      entry,
      check: DefinitionCheck::default(),
    };

    checker.check_part(schema, "");

    checker.check
  }

  /// Checks what is written in the part at `base`, which `schema` describes, and that nothing it needs is missing.
  fn check_part(&mut self, schema: &'a LtxSchema, base: &str) {
    let children: BTreeMap<&'a str, DefinitionEntryChild<'a>> = self.entry.list_children(base);
    let fields: LtxSchemaFields<'a> = self.schemas.join_fields(schema, |name| {
      children
        .get(name)
        .map(|child| match child.field.map(|field| &field.value) {
          Some(LtxValue::Text(text)) => text.as_str(),
          Some(LtxValue::List(_) | LtxValue::Record(_)) | None => "",
        })
    });

    for (name, field) in fields.iter() {
      if let Some(child) = children.get(name) {
        self.check_child(&field.value, *child, &Self::join(base, name));
      } else if field.presence == LtxSchemaPresence::Required {
        self.check_left_out(&field.value, &Self::join(base, name), base);
      }
    }

    // Fields that a pattern or `*` describes are known only as they are met.
    for (name, child) in children.iter().filter(|(name, _)| !fields.is_named(name)) {
      let path: String = Self::join(base, name);

      match fields.find(name) {
        Some(field) => self.check_child(&field.value, *child, &path),
        // The word that picks further fields is reported itself, as missing or as no such word.
        None if fields.is_unpicked() => {}
        None => self.warn_unread(
          &path,
          EditDistance::find_closest(name, fields.iter().map(|(name, _)| name)),
        ),
      }
    }
  }

  /// Checks a needed `value` at `path`, where nothing is written, inside the part at `base`.
  fn check_left_out(&mut self, value: &'a LtxSchemaType, path: &str, base: &str) {
    if self.is_part(value) {
      // A part left out still reports the fields it needs.
      self.check_part_at(value, path);
    } else {
      self.refuse_missing(path, base);
    }
  }

  /// Checks `child`, written at `path`, as a `value`.
  fn check_child(&mut self, value: &'a LtxSchemaType, child: DefinitionEntryChild<'a>, path: &str) {
    match self.schemas.resolve(value) {
      LtxSchemaType::Scalar {
        scalar: LtxSchemaScalar::Any,
        ..
      } => {}
      value @ LtxSchemaType::Schema(_) => self.check_child_part(value, child, path),
      LtxSchemaType::List {
        items,
        min_items,
        max_items,
      } if self.is_part(items) => {
        self.refuse_value(
          child,
          path,
          "is a list of records, each numbered: write its fields under 1, 2, 3",
        );

        let records: Vec<&str> = self.list_records(path);

        if !records.is_empty()
          && let Err(message) = LtxSchemaSet::check_count(records.len(), *min_items, *max_items)
        {
          self.refuse(self.entry.locate(path), path, message);
        }

        for record in records {
          self.check_part_at(items, &Self::join(path, record));
        }
      }
      LtxSchemaType::Map { keys, values } if self.is_part(values) => {
        self.refuse_value(child, path, "holds parts, each under a name of its own, not a value");

        for (name, child) in self.entry.list_children(path) {
          let part: String = Self::join(path, name);

          if DefinitionEntry::is_numbered(name) {
            self.refuse(
              self.entry.locate(&part),
              &part,
              "is a part under a name of its own, which is no number",
            );
          } else {
            self.check_key(keys.as_deref(), name, &part, self.entry.locate(&part));
            self.check_child_part(values, child, &part);
          }
        }
      }
      LtxSchemaType::Map { keys, values } => {
        self.refuse_value(
          child,
          path,
          if keys.is_some() {
            "holds values, each under the name of a definition, not one"
          } else {
            "holds values, each under a name of its own, not one"
          },
        );
        self.check_values(keys.as_deref(), values, path);
      }
      value => {
        if child.is_part {
          self.refuse_first(
            self.entry.list_under(path).map(|(_, written)| written),
            path,
            if matches!(value, LtxSchemaType::List { .. }) {
              "is a list on one line, split by commas"
            } else {
              "holds one value, not fields of its own"
            },
          );
        }

        if let Some(written) = child.field {
          self.check_line(value, written, path);
        }
      }
    }
  }

  /// Checks `child`, written at `path`, as a part whose type is `value`.
  fn check_child_part(&mut self, value: &'a LtxSchemaType, child: DefinitionEntryChild<'a>, path: &str) {
    self.refuse_value(child, path, "holds fields of its own, not a value");
    self.check_part_at(value, path);
  }

  /// Returns the names of the records in the list at `path`, refusing what stands there and is none. A number that does
  /// not read, such as `01`, is among them, as it is reported where the files are merged.
  fn list_records(&mut self, path: &str) -> Vec<&'a str> {
    let children: BTreeMap<&'a str, DefinitionEntryChild<'a>> = self.entry.list_children(path);
    let (numbered, named): (Vec<&'a str>, Vec<&'a str>) = children
      .keys()
      .copied()
      .partition(|name| DefinitionEntry::is_numbered(name));

    for name in named {
      let record: String = Self::join(path, name);

      self.refuse(
        self.entry.locate(&record),
        &record,
        "is a record of a list, which is named by its number: write 1, 2, 3",
      );
    }

    self.refuse_first(
      numbered.iter().filter_map(|name| children[name].field),
      path,
      "is a list of records, each holding fields of its own, not a value",
    );

    numbered
  }

  /// Checks each value of the map at `path`, a line whose type is `value` under a name whose type is `keys`.
  fn check_values(&mut self, keys: Option<&'a LtxSchemaType>, value: &'a LtxSchemaType, path: &str) {
    let entry: &'a DefinitionEntry = self.entry;

    // The name of a definition may have dots.
    if keys.is_none() {
      let nested = entry.list_under(path).filter(|(name, _)| name.contains('.'));

      self.refuse_first(
        nested.map(|(_, written)| written),
        path,
        "holds values, each under a name without a dot",
      );
    }

    for (name, written) in entry.list_under(path) {
      let path: String = Self::join(path, name);

      self.check_key(keys, name, &path, &written.location);
      self.check_line(value, written, &path);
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
        Some(kind) => self.check.references.push(DefinitionReferenceUse {
          target: DefinitionKey::new(kind, name),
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

  /// Refuses the value of `child`, at `path`, for a `reason` that nothing may stand there itself.
  fn refuse_value(&mut self, child: DefinitionEntryChild<'_>, path: &str, reason: &str) {
    self.refuse_first(child.field.into_iter(), path, reason);
  }

  /// Refuses the field at `path` for `reason` at the first line of the `written` ones, if there is one.
  fn refuse_first<'f>(&mut self, written: impl Iterator<Item = &'f DefinitionEntryField>, path: &str, reason: &str) {
    if let Some(location) = written.map(|written| &written.location).min() {
      self.refuse(location, path, reason);
    }
  }

  /// Warns that nothing reads what is written at `path` or under it, beside the `closest` name of a field.
  fn warn_unread(&mut self, path: &str, closest: Option<&str>) {
    let advice: String = closest
      .map(|closest| format!("; did you mean '{closest}'?"))
      .unwrap_or_default();

    self.check.issues.push(
      DefinitionIssue::of_field(
        self.entry.locate(path),
        self.key,
        path,
        format!("nothing reads it{advice}"),
      )
      .into_warning(),
    );
  }

  fn refuse(&mut self, location: &DefinitionLocation, path: &str, message: impl Into<String>) {
    self
      .check
      .issues
      .push(DefinitionIssue::of_field(location, self.key, path, message));
  }

  fn is_part(&self, value: &LtxSchemaType) -> bool {
    matches!(self.schemas.resolve(value), LtxSchemaType::Schema(_))
  }

  fn join(base: &str, name: &str) -> String {
    if base.is_empty() {
      String::from(name)
    } else {
      format!("{base}.{name}")
    }
  }
}
