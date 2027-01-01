use xrf_collections::OrderedMap;

use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_pattern::LtxSchemaPattern;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Schema of a section, a definition, a part of one, or a single value.
///
/// It is closed: a field that nothing here describes is not one of its fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LtxSchema {
  /// Kind of definition it governs.
  pub kind: Option<String>,
  /// Names of the kind that exist without a definition, so none may declare them.
  pub built_in: Vec<String>,
  /// Field whose word is the name of a call that stands for the part, `None` for one written as a record alone.
  pub call: Option<String>,
  /// Description for a person, empty when none is written.
  pub description: String,
  /// Fields by name, in the order declared.
  pub fields: OrderedMap<String, LtxSchemaField>,
  /// Fields whose names match a pattern, in the order declared: of two that match a name, the later describes it.
  pub patterns: Vec<LtxSchemaPattern>,
  /// Type of every other field, `None` when there may be no other.
  pub rest: Option<LtxSchemaField>,
  /// Type of the value, for a schema that describes one value and has no fields.
  pub value: Option<LtxSchemaType>,
}

impl LtxSchema {
  /// Name of the declaration that describes every field no other does.
  pub(crate) const REST: &'static str = "*";

  /// Returns what the last pattern that matches `name` describes.
  pub(crate) fn find_pattern(&self, name: &str) -> Option<&LtxSchemaField> {
    self
      .patterns
      .iter()
      .rfind(|pattern| pattern.is_match(name))
      .map(|pattern| &pattern.field)
  }

  /// Returns every declaration of the schema, each named as a schema file writes it.
  pub(crate) fn list_declared(&self) -> impl Iterator<Item = (&str, &LtxSchemaField)> {
    self
      .fields
      .iter()
      .map(|(name, field)| (name.as_str(), field))
      .chain(self.patterns.iter().map(|pattern| (pattern.get_name(), &pattern.field)))
      .chain(self.rest.iter().map(|field| (Self::REST, field)))
  }
}
