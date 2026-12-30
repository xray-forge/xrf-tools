use xrf_collections::OrderedMap;

use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_pattern::LtxSchemaPattern;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Schema of a section, a definition, a part of one, or a single value.
///
/// It is closed: a field that nothing here describes is not one of its fields.
#[derive(Clone, Debug, Default)]
pub struct LtxSchema {
  /// Kind of definition it governs.
  pub kind: Option<String>,
  /// Description for a person, empty when none is written.
  pub description: String,
  /// Fields by name, in the order declared.
  pub fields: OrderedMap<String, LtxSchemaField>,
  /// Fields whose names match a pattern, in the order declared.
  pub patterns: Vec<LtxSchemaPattern>,
  /// Type of every other field, `None` when there may be no other.
  pub rest: Option<LtxSchemaField>,
  /// Type of the value, for a schema that describes one value and has no fields.
  pub value: Option<LtxSchemaType>,
}

impl LtxSchema {
  /// Returns what describes the field `name`: its own declaration, else the first pattern that matches it, else the
  /// type of every other field.
  pub fn find_field(&self, name: &str) -> Option<&LtxSchemaField> {
    self
      .fields
      .get(name)
      .or_else(|| self.find_pattern(name))
      .or(self.rest.as_ref())
  }

  /// Returns what the first pattern that matches `name` describes.
  pub fn find_pattern(&self, name: &str) -> Option<&LtxSchemaField> {
    self
      .patterns
      .iter()
      .find(|pattern| pattern.is_match(name))
      .map(|pattern| &pattern.field)
  }

  /// Returns every declaration of the schema, each named as a schema file writes it.
  pub(crate) fn list_declared(&self) -> impl Iterator<Item = (&str, &LtxSchemaField)> {
    self
      .fields
      .iter()
      .map(|(name, field)| (name.as_str(), field))
      .chain(self.patterns.iter().map(|pattern| (pattern.get_name(), &pattern.field)))
      .chain(self.rest.iter().map(|field| ("*", field)))
  }
}
