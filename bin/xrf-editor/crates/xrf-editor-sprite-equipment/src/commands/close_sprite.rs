use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::sprite::EquipmentSpriteDocuments;

/// Closes the sheets in `session_ids`, open or still opening.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_sprite")]
pub(crate) fn sprite_equipment_close_sprite(
  documents: State<'_, EquipmentSpriteDocuments>,
  session_ids: Vec<SessionId>,
) {
  documents.close(&session_ids);
}
