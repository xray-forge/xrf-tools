use serde::Serialize;

/// Requested item whose configs could not be read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemFailure {
  /// Section that declares the item.
  pub section: String,
  pub reason: String,
}
