use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionId;

use crate::items::EquipmentItemsRead;
use crate::sprite::{EquipmentSpriteDocuments, EquipmentSpriteOpen};

/// How the configs of an open sheet's trees draw the items `sections`, as their files stand now, read on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_items")]
pub(crate) async fn sprite_equipment_read_items(
  sheet_id: SessionId,
  sections: Vec<String>,
  assets: State<'_, AssetMountState>,
  documents: State<'_, EquipmentSpriteDocuments>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<EquipmentItemsRead> {
  let open: EquipmentSpriteOpen = documents.require(sheet_id)?.metadata.open.clone();
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Reading how items' icons are drawn", move || {
      Ok(EquipmentItemsRead::read(&open.read_items(&assets)?, &sections))
    })
    .await?
}
