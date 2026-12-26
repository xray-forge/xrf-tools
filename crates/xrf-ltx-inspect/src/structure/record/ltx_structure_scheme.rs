use serde::Serialize;

/// Scheme a resolved section is bound to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxStructureScheme {
  pub name: String,
  /// Whether a scheme file declares it; the verifier reports one that is undeclared.
  pub is_declared: bool,
}
