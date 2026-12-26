use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::draft::EquipmentSheetDrafts;

/// Closes the drafts in `session_ids`, composed or still composing, saved or not.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_draft")]
pub(crate) fn sprite_equipment_close_draft(drafts: State<'_, EquipmentSheetDrafts>, session_ids: Vec<SessionId>) {
  drafts.close(&session_ids);
}
