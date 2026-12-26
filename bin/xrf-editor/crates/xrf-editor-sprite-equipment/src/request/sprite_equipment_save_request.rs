use serde::Deserialize;
use xrf_editor_core::session::SessionId;
use xrf_icon_renderer::ItemRenderChange;
use xrf_sprite::EquipmentSlotEdits;

use crate::picture::EquipmentItemPaste;

/// Request to save an open sheet and the configs of its items in one commit.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentSaveRequest {
  /// Open sheet, overwritten when its pictures or slots change.
  pub sheet_id: SessionId,
  /// Draft whose pictures are written, or `None` to keep the sheet's own.
  pub draft_id: Option<SessionId>,
  /// New render settings of items.
  pub renders: Vec<ItemRenderChange>,
  /// New item places, moving every item of a slot together, and the sheet size when it changes.
  pub edits: EquipmentSlotEdits,
  /// Pictures pasted over items, painted wherever the items lie.
  pub pastes: Vec<EquipmentItemPaste>,
  /// Sections of the items to return, read again after the save.
  pub sections: Vec<String>,
}
