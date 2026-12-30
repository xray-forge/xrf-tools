use serde::Serialize;

/// What a schema says of one field.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSchemaFieldDeclaration {
  /// Type in words, such as `u32`, `f32 above 0` or `a list of section`.
  pub data_type: String,
  /// Whether the field may be left out.
  pub is_optional: bool,
  /// Whether a pattern or `*` describes the field, rather than its own name.
  pub is_by_pattern: bool,
}
