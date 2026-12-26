use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::sprite::{EquipmentSpriteDocument, EquipmentSpriteDocuments, EquipmentSpriteMetadata};

/// Reads the sheet of `previous_id` again, with its original request, into the new handle `session_id`.
///
/// The previous handle stays open and unchanged, also when the reload fails; the page closes it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "reload_sprite")]
pub(crate) async fn sprite_equipment_reload_sprite(
  session_id: SessionId,
  previous_id: SessionId,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
  documents: State<'_, EquipmentSpriteDocuments>,
) -> TauriResult<SessionSnapshot<EquipmentSpriteMetadata>> {
  let reloaded = EquipmentSpriteDocument::reload(&documents, &execution, &assets, session_id, previous_id).await?;

  Ok(reloaded.map(|document| document.metadata.clone()))
}
