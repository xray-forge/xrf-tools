use serde::Serialize;

use crate::resolved::LtxResolvedFieldOrigin;
use crate::schema::LtxSchemaBindingState;

/// Schema that a resolved section takes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSchemaBinding {
  /// Name of the schema, with its `$`.
  pub name: String,
  /// Description for a person, empty when none is written.
  pub description: String,
  pub state: LtxSchemaBindingState,
  /// Origin of the `$schema` field, absent when the section's own name before the `@` gives the schema.
  pub origin: Option<LtxResolvedFieldOrigin>,
}
