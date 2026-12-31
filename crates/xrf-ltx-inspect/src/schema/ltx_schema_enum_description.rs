use serde::Serialize;

/// Description in a schema of one word that a field takes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSchemaEnumDescription {
  pub word: String,
  pub description: String,
}
