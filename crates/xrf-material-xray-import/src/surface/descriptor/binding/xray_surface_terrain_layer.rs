use serde::Serialize;

/// One of a terrain's four details, with its bump.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XraySurfaceTerrainLayer {
  /// Engine path of the detail texture, without extension.
  pub reference: String,
  /// Bump of the detail: its reference with `_bump` appended.
  pub bump: String,
}
