use std::fmt::{Display, Write};
use std::ptr;

use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_kind_schema::DefinitionKindSchema;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_schema::DefinitionSchema;
use crate::schema::definition_shape::DefinitionShape;
use crate::schema::definition_value_type::DefinitionValueType;

/// Writes a definition of one kind with every field it may hold, for a person to copy and fill in.
///
/// A required field is left empty, so the game reports each one not filled in. Any other is a comment at its default.
/// Every field has its whole path under one header, so a line works as soon as it is uncommented.
pub(crate) struct DefinitionTemplate {
  text: String,
  /// Parts already written, each with its path, so a later field holding the same part refers to it.
  written: Vec<(&'static DefinitionSchema, String)>,
}

impl DefinitionTemplate {
  /// Width comments wrap at, in columns.
  const WIDTH: usize = 100;

  pub(crate) fn write(kind: &DefinitionKindSchema) -> String {
    let mut template: Self = Self {
      text: String::new(),
      written: Vec::new(),
    };

    template.push_comment(kind.schema.help);
    template.push_line(format_args!("\n[{0}.my_{0}]", kind.name));
    template.write_fields(kind.schema, "", None);

    template.text
  }

  /// Writes the fields of `schema`, the part at `path`.
  ///
  /// `optional` is the path of the nearest enclosing part that may be left out. Fields required inside it are not
  /// required of the definition.
  fn write_fields(&mut self, schema: &'static DefinitionSchema, path: &str, optional: Option<&str>) {
    for field in &schema.fields {
      let path: String = if path.is_empty() {
        String::from(field.name)
      } else {
        format!("{path}.{}", field.name)
      };

      self.push_line("");

      match field.shape {
        DefinitionShape::Value(value) => self.write_value(field, &field.describe_value(value), value, &path, optional),
        DefinitionShape::List(value) => {
          let takes: String = format!("{}; several are split by commas", field.describe_value(value));

          self.write_value(field, &takes, value, &path, optional);
        }
        DefinitionShape::Part(part) => {
          let own: Option<&str> = match field.presence {
            DefinitionPresence::Optional => Some(&path),
            _ => None,
          };

          self.push_comment(&format!("--- {path}: {}", field.help));
          self.write_part(part(), &path, own.or(optional));
        }
        DefinitionShape::Records(record) => {
          self.push_comment(&format!(
            "--- {path}: {} A list: the next is {path}.2, then {path}.3.",
            field.help
          ));

          let record_path: String = format!("{path}.1");

          self.write_part(record(), &record_path, Some(&record_path));
        }
      }
    }
  }

  /// Writes the part `schema` at `path`, or a reference to the same part written earlier.
  fn write_part(&mut self, schema: &'static DefinitionSchema, path: &str, optional: Option<&str>) {
    let written: Option<String> = self
      .written
      .iter()
      .find(|(written, _)| ptr::eq(*written, schema))
      .map(|(_, path)| path.clone());

    // Fields the definition requires are always written in full; an optional part only lists its required ones.
    if let Some(written) = written
      && (optional.is_some() || !schema.is_required())
    {
      self.push_comment(&format!("Its fields are those of {written}, written {path}.<field>."));
      self.write_needed(schema, path);

      return;
    }

    self.written.push((schema, String::from(path)));
    self.write_fields(schema, path, optional);
  }

  /// Writes the required fields of the part `schema` at `path`, without help, which stands where the part is written.
  fn write_needed(&mut self, schema: &DefinitionSchema, path: &str) {
    for field in &schema.fields {
      if field.presence != DefinitionPresence::Required {
        continue;
      }

      let path: String = format!("{path}.{}", field.name);

      match field.shape {
        DefinitionShape::Value(_) | DefinitionShape::List(_) => self.push_line(format_args!("; {path} =")),
        DefinitionShape::Part(part) => self.write_needed(part(), &path),
        DefinitionShape::Records(_) => {}
      }
    }
  }

  fn write_value(
    &mut self,
    field: &DefinitionFieldSchema,
    takes: &str,
    value: DefinitionValueType,
    path: &str,
    optional: Option<&str>,
  ) {
    let need: String = match (field.presence, optional) {
      (DefinitionPresence::Required, None) => String::from(" Required."),
      (DefinitionPresence::Required, Some(optional)) => format!(" Required where {optional} is written."),
      _ => String::new(),
    };

    self.push_comment(field.help);
    self.push_comment(&format!("Takes {takes}.{need}"));

    if let DefinitionValueType::Choice(choices) = value {
      let words: Vec<&str> = choices.iter().map(|choice| choice.name).collect();

      self.push_comment(&format!("Words: {}.", words.join(", ")));
    }

    match (field.presence, optional) {
      (DefinitionPresence::Required, None) => self.push_line(format_args!("{path} =")),
      (DefinitionPresence::Default(text), _) => self.push_line(format_args!("; {path} = {text}")),
      _ => self.push_line(format_args!("; {path} =")),
    }
  }

  /// Writes `text` as comment lines.
  fn push_comment(&mut self, text: &str) {
    let mut line: String = String::from(";");

    for word in text.split_whitespace() {
      if line.len() + 1 + word.len() > Self::WIDTH && line.len() > 1 {
        self.push_line(&line);
        line.truncate(1);
      }

      line.push(' ');
      line.push_str(word);
    }

    self.push_line(&line);
  }

  fn push_line(&mut self, line: impl Display) {
    // Writing to a `String` never fails.
    let _ = writeln!(self.text, "{line}");
  }
}
