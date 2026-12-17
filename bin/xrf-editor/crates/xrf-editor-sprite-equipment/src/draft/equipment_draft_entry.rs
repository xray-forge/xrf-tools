use serde::Serialize;
use uuid::Uuid;
use xrf_sprite::EquipmentSheetPicture;

/// One slot of a draft, and the image it shows.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentDraftEntry {
  /// What to ask its image by; another once it is drawn again.
  pub image_id: Uuid,
  pub picture: EquipmentSheetPicture,
}
