use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::picture::EquipmentPastedPictures;

/// Closes the pasted pictures in `session_ids`, saved or not.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_pictures")]
pub(crate) fn sprite_equipment_close_pictures(
  pictures: State<'_, EquipmentPastedPictures>,
  session_ids: Vec<SessionId>,
) {
  pictures.close(&session_ids);
}
