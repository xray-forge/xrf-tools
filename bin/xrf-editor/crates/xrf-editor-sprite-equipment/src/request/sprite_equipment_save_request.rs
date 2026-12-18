use serde::Deserialize;
use xrf_editor_core::session::SessionId;
use xrf_icon_renderer::ItemRenderChange;
use xrf_sprite::EquipmentSlotEdits;

use crate::picture::EquipmentItemPaste;

/// What the one Save of an open sheet writes, all or none: the sheet, and the configs of its items.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentSaveRequest {
  /// The open sheet, written over where its pictures or slots change.
  pub sheet_id: SessionId,
  /// The new sheet whose pictures it takes, or none to keep its own.
  pub draft_id: Option<SessionId>,
  /// How items are drawn from now on.
  pub renders: Vec<ItemRenderChange>,
  /// Where items lie from now on, every item of a slot moving with it, and the sheet's cells where its grid changes.
  pub edits: EquipmentSlotEdits,
  /// Pictures pasted over items' slots, painted wherever the items lie.
  pub pastes: Vec<EquipmentItemPaste>,
  /// The items to answer as the files say once they are written.
  pub sections: Vec<String>,
}
