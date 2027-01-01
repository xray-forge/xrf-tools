use std::fmt::Display;
use std::ops::Bound;

use xrf_ltx::{LtxValue, LtxValueField};

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::read::declaration::ltx_schema_declaration::LtxSchemaDeclaration;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Writer of a schema file, each field in its shortest form.
///
/// [`LtxSchemaReader`](crate::LtxSchemaReader) reads the text back as the same schemas, unless one of their texts has a
/// `;` after another quoted text of its line, where LTX starts a comment.
pub struct LtxSchemaWriter;

impl LtxSchemaWriter {
  /// Returns the text of a file with `schemas`, by name, its lines ending in LF.
  pub fn write(schemas: &LtxSchemaSet) -> String {
    schemas
      .iter()
      .map(|(name, schema)| Self::write_schema(name, schema))
      .collect::<Vec<String>>()
      .join("\n")
  }

  fn write_schema(name: &str, schema: &LtxSchema) -> String {
    let mut lines: Vec<String> = vec![format!("[${name}]")];

    if let Some(kind) = &schema.kind {
      lines.push(Self::format_line(LtxSchemaKeyword::Kind.as_name(), kind));
    }

    if !schema.built_in.is_empty() {
      lines.push(Self::format_line(
        LtxSchemaKeyword::BuiltIn.as_name(),
        Self::create_words(&schema.built_in),
      ));
    }

    if let Some(call) = &schema.call {
      lines.push(Self::format_line(LtxSchemaKeyword::Call.as_name(), call));
    }

    if !schema.description.is_empty() {
      lines.push(Self::format_line(
        LtxSchemaKeyword::SchemaDescription.as_name(),
        Self::quote(&schema.description),
      ));
    }

    if let Some(value) = &schema.value {
      lines.push(Self::format_line(
        LtxSchemaKeyword::Value.as_name(),
        Self::format_declaration(value, &LtxSchemaPresence::Required),
      ));
    }

    for (name, field) in &schema.fields {
      lines.push(Self::format_line(
        name,
        Self::format_declaration(&field.value, &field.presence),
      ));
      Self::write_field_lines(name, field, &mut lines);
    }

    let patterns = schema
      .patterns
      .iter()
      .map(|pattern| (pattern.get_name(), &pattern.field));

    // These describe what is written, so they do not say that it may be left out.
    for (name, field) in patterns.chain(schema.rest.iter().map(|field| (LtxSchema::REST, field))) {
      lines.push(Self::format_line(
        name,
        Self::format_declaration(&field.value, &LtxSchemaPresence::Required),
      ));
      Self::write_field_lines(name, field, &mut lines);
    }

    lines.iter().map(|line| format!("{line}\n")).collect()
  }

  /// Writes the lines below the field `name`: its description, those of its words, and the schemas its words join.
  fn write_field_lines(name: &str, field: &LtxSchemaField, lines: &mut Vec<String>) {
    if !field.description.is_empty() {
      lines.push(Self::format_line(
        format!("{name}.{}", LtxSchemaKeyword::FieldDescription.as_name()),
        Self::quote(&field.description),
      ));
    }

    for (word, description) in &field.enum_descriptions {
      lines.push(Self::format_line(
        format!("{name}.{}.{word}", LtxSchemaKeyword::EnumDescriptions.as_name()),
        Self::quote(description),
      ));
    }

    for (word, schema) in &field.mapping {
      lines.push(Self::format_line(
        format!("{name}.{}.{word}", LtxSchemaKeyword::Mapping.as_name()),
        format!("${schema}"),
      ));
    }
  }

  /// Formats a field's `value` and `presence`: a name with its marks where they say it all, else a record.
  fn format_declaration(value: &LtxSchemaType, presence: &LtxSchemaPresence) -> String {
    let marks: Option<(String, &str)> = match value {
      LtxSchemaType::List {
        items,
        min_items: None,
        max_items: None,
      } => items.find_name().map(|name| (name, LtxSchemaDeclaration::LIST_MARK)),
      value => value.find_name().map(|name| (name, "")),
    };

    match (marks, presence) {
      (Some((name, list)), LtxSchemaPresence::Required) => format!("{name}{list}"),
      (Some((name, list)), LtxSchemaPresence::Optional) => {
        format!("{}{name}{list}", LtxSchemaDeclaration::OPTIONAL_MARK)
      }
      _ => {
        let mut fields: Vec<LtxValueField> = Self::list_record_fields(value);

        match presence {
          LtxSchemaPresence::Required => {}
          LtxSchemaPresence::Optional => fields.push(Self::create_text(LtxSchemaKeyword::Optional, true)),
          LtxSchemaPresence::Default(default) => {
            fields.push(Self::create_field(LtxSchemaKeyword::Default, default.clone()));
          }
        }

        LtxValue::Record(fields).to_string()
      }
    }
  }

  /// Creates the value that describes a type inside another.
  fn create_type(value: &LtxSchemaType) -> LtxValue {
    value
      .find_name()
      .map_or_else(|| LtxValue::Record(Self::list_record_fields(value)), LtxValue::Text)
  }

  /// Returns the fields of the record that describes `value`.
  fn list_record_fields(value: &LtxSchemaType) -> Vec<LtxValueField> {
    match value {
      LtxSchemaType::Scalar { scalar, bounds, unit } => [
        Some(Self::create_text(LtxSchemaKeyword::Type, scalar.as_name())),
        Self::create_end(
          bounds.min,
          LtxSchemaKeyword::Minimum,
          LtxSchemaKeyword::ExclusiveMinimum,
        ),
        Self::create_end(
          bounds.max,
          LtxSchemaKeyword::Maximum,
          LtxSchemaKeyword::ExclusiveMaximum,
        ),
        unit
          .as_ref()
          .map(|unit| Self::create_text(LtxSchemaKeyword::Unit, Self::quote(unit))),
      ]
      .into_iter()
      .flatten()
      .collect(),
      LtxSchemaType::Enum(words) => vec![Self::create_field(LtxSchemaKeyword::Enum, Self::create_words(words))],
      LtxSchemaType::AnyOf(types) => vec![Self::create_field(
        LtxSchemaKeyword::AnyOf,
        LtxValue::List(types.iter().map(Self::create_type).collect()),
      )],
      LtxSchemaType::Reference(name) => vec![Self::create_text(LtxSchemaKeyword::Reference, format!("${name}"))],
      LtxSchemaType::Schema(name) => vec![Self::create_text(LtxSchemaKeyword::Type, format!("${name}"))],
      LtxSchemaType::List {
        items,
        min_items,
        max_items,
      } => [
        Some(Self::create_field(LtxSchemaKeyword::Items, Self::create_type(items))),
        min_items.map(|count| Self::create_text(LtxSchemaKeyword::MinItems, count)),
        max_items.map(|count| Self::create_text(LtxSchemaKeyword::MaxItems, count)),
      ]
      .into_iter()
      .flatten()
      .collect(),
      LtxSchemaType::Tuple(items) => vec![Self::create_field(
        LtxSchemaKeyword::Tuple,
        LtxValue::List(
          items
            .iter()
            .map(|item| match Self::create_type(&item.value) {
              LtxValue::Text(name) if item.is_optional => {
                LtxValue::Text(format!("{}{name}", LtxSchemaDeclaration::OPTIONAL_MARK))
              }
              value => value,
            })
            .collect(),
        ),
      )],
      LtxSchemaType::Map { keys, values } => keys
        .iter()
        .map(|keys| Self::create_field(LtxSchemaKeyword::Keys, Self::create_type(keys)))
        .chain([Self::create_field(LtxSchemaKeyword::Values, Self::create_type(values))])
        .collect(),
    }
  }

  /// Creates the field for one end of a number's bounds, `None` for an open end.
  fn create_end(end: Bound<f64>, included: LtxSchemaKeyword, excluded: LtxSchemaKeyword) -> Option<LtxValueField> {
    match end {
      Bound::Included(number) => Some(Self::create_text(included, number)),
      Bound::Excluded(number) => Some(Self::create_text(excluded, number)),
      Bound::Unbounded => None,
    }
  }

  fn create_words(words: &[String]) -> LtxValue {
    LtxValue::List(words.iter().cloned().map(LtxValue::Text).collect())
  }

  fn create_text(keyword: LtxSchemaKeyword, text: impl Display) -> LtxValueField {
    Self::create_field(keyword, LtxValue::Text(text.to_string()))
  }

  fn create_field(keyword: LtxSchemaKeyword, value: LtxValue) -> LtxValueField {
    LtxValueField {
      name: String::from(keyword.as_name()),
      value,
    }
  }

  fn format_line(name: impl Display, value: impl Display) -> String {
    format!("{name} = {value}")
  }

  /// Returns a text for people in quotes, so its commas, brackets and `;` are no syntax.
  fn quote(text: &str) -> String {
    format!("\"{text}\"")
  }
}
