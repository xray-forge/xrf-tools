use std::fmt::Display;

use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_schema::DefinitionSchema;
use crate::write::written_definition::WrittenDefinition;
use crate::write::written_field::WrittenField;

/// Writes one definition by the schema the game reads it by: what stands at its default is left out, and what the game
/// would not take is told as an issue.
#[derive(Clone, Debug)]
pub struct DefinitionWriter {
  kind: &'static str,
  schema: &'static DefinitionSchema,
  /// The part whose header fields are written under.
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

  /// Puts the fields written after it under the header of the part `part`, or of the definition itself where empty. A
  /// part nothing is written in has no header.
  pub fn start_part(&mut self, part: &str) {
    self.part = String::from(part);
  }

  /// Writes `value` as the field at `path` of the part started last. One the game does not read, or takes another
  /// value for, is told as an issue.
  pub fn write(&mut self, path: &str, value: impl Display) {
    let mut field: WrittenField = WrittenField {
      part: self.part.clone(),
      name: String::from(path),
      text: value.to_string(),
      is_default: false,
    };
    let path: String = field.get_path();

    match self.schema.find_field(&path) {
      Ok(schema) => {
        if let Err(message) = schema.check_text(&field.text) {
          self.issues.push(format!("{path}: {message}"));
        }

        field.is_default = matches!(schema.presence, DefinitionPresence::Default(default)
          if schema.shape.is_same(default, &field.text));
      }
      Err(error) => self.issues.push(format!("{}: {}", error.get_path(), error.describe())),
    }

    self.fields.push(field);
  }

  /// Returns the definition, its fields at their defaults left out. A part that is there only by what it holds keeps
  /// the last of them where it holds nothing else.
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
