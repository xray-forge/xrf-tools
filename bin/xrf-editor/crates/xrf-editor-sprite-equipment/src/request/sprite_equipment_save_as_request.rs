use std::path::PathBuf;

use serde::Deserialize;
use xrf_editor_core::session::SessionId;
use xrf_sprite::EquipmentSlotEdits;

use crate::picture::EquipmentItemPaste;

/// Request to write an edited sheet to another file, leaving the open sheet and the configs unchanged.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentSaveAsRequest {
  /// Open sheet whose slots are laid out.
  pub sheet_id: SessionId,
  /// Draft whose pictures are written, or `None` for the open sheet's own.
  pub draft_id: Option<SessionId>,
  /// Item places, and the sheet size when it changes.
  pub edits: EquipmentSlotEdits,
  /// Pictures pasted over items, painted wherever the items lie.
  pub pastes: Vec<EquipmentItemPaste>,
  /// Path of the `.dds` or `.png` to write, replacing an existing file.
  pub path: PathBuf,
}
