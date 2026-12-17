use serde::Serialize;

/// An item asked for whose configs could not be read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemFailure {
  /// The section declaring the item.
  pub section: String,
  pub reason: String,
}
