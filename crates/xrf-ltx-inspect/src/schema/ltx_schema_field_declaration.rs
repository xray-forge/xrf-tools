use serde::Serialize;

use crate::schema::LtxSchemaEnumDescription;

/// Declaration of one field in a schema.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSchemaFieldDeclaration {
  /// Description for a person, empty when none is written.
  pub description: String,
  /// Type in words, such as `u32`, `f32 above 0` or `a list of section`; a shared value is written out.
  pub data_type: String,
  /// Words of the field that have a description.
  pub enum_descriptions: Vec<LtxSchemaEnumDescription>,
  /// Whether the field may be left out.
  pub is_optional: bool,
  /// Value of a field that is left out, absent when the schema states none.
  pub default: Option<String>,
  /// Whether a pattern or `*` describes the field, rather than its own name.
  pub is_by_pattern: bool,
}
