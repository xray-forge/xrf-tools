use serde::Serialize;
use xrf_ltx::LtxFieldScheme;

/// Declaration of one field in a scheme.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSchemeFieldDeclaration {
  /// Type as the scheme spells it, such as `u32`, `enum:pistol,rifle` or `condlist`.
  pub data_type: String,
  pub is_array: bool,
  pub is_optional: bool,
  /// Whether this is the scheme's catch-all `*` rather than a named field.
  pub is_any: bool,
}

impl LtxSchemeFieldDeclaration {
  /// Creates the record of a field the scheme declares by name.
  pub(crate) fn of_named(declared: &LtxFieldScheme) -> Self {
    Self::of(declared, false)
  }

  /// Creates the record of the scheme's catch-all `*`.
  pub(crate) fn of_any(declared: &LtxFieldScheme) -> Self {
    Self::of(declared, true)
  }

  fn of(declared: &LtxFieldScheme, is_any: bool) -> Self {
    Self {
      data_type: declared.data_type.to_string(),
      is_any,
      is_array: declared.is_array,
      is_optional: declared.is_optional,
    }
  }
}
