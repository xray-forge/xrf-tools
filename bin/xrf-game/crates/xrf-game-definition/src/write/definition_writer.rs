use std::fmt::Display;

use xrf_ltx::LtxValue;

use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_schema::DefinitionSchema;
use crate::schema::definition_shape::DefinitionShape;
use crate::schema::definition_value_type::DefinitionValueType;
use crate::write::written_definition::WrittenDefinition;
use crate::write::written_field::WrittenField;

/// Writes one definition by its schema, leaving out fields at their defaults and reporting values the game would
/// refuse.
#[derive(Clone, Debug)]
pub struct DefinitionWriter {
  kind: &'static str,
  schema: &'static DefinitionSchema,
  /// Part whose header the next fields are written under.
  part: String,
  fields: Vec<WrittenField>,
  issues: Vec<String>,
}

impl DefinitionWriter {
  /// Starts a definition that reads into `T`.
  pub fn new<T: DefinitionType>() -> Self {
    Self {
      kind: <T::Kind as DefinitionKind>::NAME,
      schema: T::describe(),
      part: String::new(),
      fields: Vec::new(),
      issues: Vec::new(),
    }
  }

  /// Starts the part `part`, or the definition itself when empty, for the fields written next. A part without fields
  /// gets no header.
  pub fn start_part(&mut self, part: &str) {
    self.part = String::from(part);
  }

  /// Writes `value` as the field at `path` of the current part.
  ///
  /// A text that would read as a list or a record is quoted. A field the schema lacks, or a value it refuses, is
  /// reported as an issue.
  pub fn write(&mut self, path: &str, value: impl Display) {
    let mut field: WrittenField = WrittenField {
      part: self.part.clone(),
      name: String::from(path),
      text: value.to_string(),
      is_default: false,
      is_split: false,
      is_in_record: false,
    };
    let path: String = field.get_path();
    let find_text = |path: &str| -> Option<String> {
      self
        .fields
        .iter()
        .find(|field| field.get_path() == path)
        .map(|field| field.text.clone())
    };

    match self.schema.find_field(&path, &find_text) {
      Ok(schema) => {
        if matches!(schema.shape, DefinitionShape::Value(DefinitionValueType::Text)) {
          field.text = LtxValue::quote_text(&field.text).into_owned();
        }

        if let Err(message) = schema.check_text(&field.text) {
          self.issues.push(format!("{path}: {message}"));
        }

        field.is_split = schema.shape.is_split();
        field.is_in_record = path
          .rsplit_once('.')
          .is_some_and(|(holder, _)| self.schema.is_record(holder));
        field.is_default = matches!(schema.presence, DefinitionPresence::Default(default)
          if schema.shape.is_same(default, &field.text));
      }
      Err(error) => self.issues.push(format!("{}: {}", error.get_path(), error.describe())),
    }

    self.fields.push(field);
  }

  /// Returns the definition without its fields at their defaults.
  ///
  /// An optional part or a record whose fields are all at their defaults keeps the last one, since it exists only
  /// through its fields.
  pub fn finish(self) -> WrittenDefinition {
    let Self {
      kind,
      schema,
      mut fields,
      issues,
      ..
    } = self;

    for index in (0..fields.len()).rev() {
      let is_lost: bool = fields[index].is_default
        && schema
          .list_optional_parts(&fields[index].get_path())
          .iter()
          .any(|part| !fields.iter().any(|field| !field.is_default && field.is_in(part)));

      if is_lost {
        fields[index].is_default = false;
      }
    }

    fields.retain(|field| !field.is_default);

    WrittenDefinition::new(kind, &fields, issues)
  }
}
