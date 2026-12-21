use serde::Serialize;
use xrf_editor_core::content::ContentId;
use xrf_sprite::EquipmentSheetPicture;

/// One slot of a draft, and the image it shows.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentDraftEntry {
  /// What to ask its image by: its bytes' id, the same in every draft showing the same image.
  pub image_id: ContentId,
  pub picture: EquipmentSheetPicture,
}
