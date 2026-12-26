use serde::Deserialize;
use xrf_editor_core::content::ContentId;
use xrf_editor_core::session::SessionId;
use xrf_math::Rect;

/// Source of a picture to copy.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum EquipmentPictureSource {
  /// Pixels of the open sheet at `cells`, as in its file.
  #[serde(rename_all = "camelCase")]
  Sheet { sheet_id: SessionId, cells: Rect<u32> },
  /// Image of a draft.
  #[serde(rename_all = "camelCase")]
  Draft { draft_id: SessionId, image_id: ContentId },
  /// Pasted picture.
  #[serde(rename_all = "camelCase")]
  Pasted { picture_id: SessionId },
}
