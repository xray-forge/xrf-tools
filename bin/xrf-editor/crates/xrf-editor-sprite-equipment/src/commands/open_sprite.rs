use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;

use crate::request::SpriteEquipmentOpenRequest;
use crate::sprite::{EquipmentSpriteDocument, EquipmentSpriteDocuments, EquipmentSpriteMetadata};

/// Open an equipment sheet with the configuration naming what sits on it, read on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_sprite")]
pub(crate) async fn sprite_equipment_open_sprite(
  request: SpriteEquipmentOpenRequest,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
  documents: State<'_, EquipmentSpriteDocuments>,
) -> TauriResult<SessionSnapshot<EquipmentSpriteMetadata>> {
  let SpriteEquipmentOpenRequest { session_id, open } = request;

  log::info!("Opening equipment sheet: {}", open.sheet.label());

  let assets: AssetMountState = AssetMountState::clone(&assets);
  let opened = documents
    .open_on_pool(&execution, session_id, "Opening an equipment sheet", move || {
      EquipmentSpriteDocument::read(&assets, open)
    })
    .await?;

  Ok(opened.map(|document| document.metadata.clone()))
}
