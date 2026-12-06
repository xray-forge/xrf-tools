use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;

use crate::sprite::{EquipmentSpriteDocuments, EquipmentSpriteMetadata};

/// The sheet `tool` holds in the asking window, the newest it opened, for a page attaching to it after a reload.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_sprite")]
pub(crate) async fn sprite_equipment_restore_sprite(
  documents: State<'_, EquipmentSpriteDocuments>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<EquipmentSpriteMetadata>> {
  Ok(
    documents
      .restore_as(&SessionScope::of(&window, tool), |document| document.metadata.clone())
      .into(),
  )
}
