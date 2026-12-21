use serde::Deserialize;
use xrf_editor_core::content::ContentId;
use xrf_editor_core::session::SessionId;
use xrf_math::Rect;

/// Where a picture copied from a sheet is shown: the pixels of some cells of the open sheet, an image of a new sheet
/// made, or a picture pasted.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum EquipmentPictureSource {
  /// The open sheet's pixels at `cells`, as its file holds them.
  #[serde(rename_all = "camelCase")]
  Sheet { sheet_id: SessionId, cells: Rect<u32> },
  /// One image of a new sheet held.
  #[serde(rename_all = "camelCase")]
  Draft { draft_id: SessionId, image_id: ContentId },
  /// A pasted picture held.
  #[serde(rename_all = "camelCase")]
  Pasted { picture_id: SessionId },
}
