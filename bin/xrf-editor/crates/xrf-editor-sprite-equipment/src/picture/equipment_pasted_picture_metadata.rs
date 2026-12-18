use serde::Serialize;

/// What a paste held: the size of the picture the clipboard had, before it was fitted to the slot.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentPastedPictureMetadata {
  pub width: u32,
  pub height: u32,
}
