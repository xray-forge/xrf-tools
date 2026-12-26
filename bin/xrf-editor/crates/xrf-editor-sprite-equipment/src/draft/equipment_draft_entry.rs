use serde::Serialize;
use xrf_editor_core::content::ContentId;
use xrf_sprite::EquipmentSheetPicture;

/// Slot of a draft and its image.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentDraftEntry {
  /// Id of the image, derived from its bytes and so shared by drafts showing the same image.
  pub image_id: ContentId,
  pub picture: EquipmentSheetPicture,
}
