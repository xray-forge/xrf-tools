use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::picture::EquipmentPastedPictures;

/// Close the pasted pictures `session_ids` name, saved or not.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_pictures")]
pub(crate) fn sprite_equipment_close_pictures(
  pictures: State<'_, EquipmentPastedPictures>,
  session_ids: Vec<SessionId>,
) {
  pictures.close(&session_ids);
}
