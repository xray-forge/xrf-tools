use std::path::PathBuf;

use serde::Deserialize;
use xrf_editor_core::session::SessionId;
use xrf_sprite::EquipmentSlotEdits;

use crate::picture::EquipmentItemPaste;

/// A sheet written to a file of its own as an open one would be saved, leaving that one and the configs as they are.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteEquipmentSaveAsRequest {
  /// The open sheet whose slots it lays out.
  pub sheet_id: SessionId,
  /// The new sheet whose pictures it shows, or none for the open sheet's own.
  pub draft_id: Option<SessionId>,
  /// Where items lie on it, and its cells where its grid changes.
  pub edits: EquipmentSlotEdits,
  /// Pictures pasted over items' slots, painted wherever the items lie.
  pub pastes: Vec<EquipmentItemPaste>,
  /// The file written, a `.dds` or a `.png`, in place of one that is there.
  pub path: PathBuf,
}
