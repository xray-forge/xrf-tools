use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionId;
use xrf_icon_renderer::ItemRenderChange;

use crate::items::EquipmentItemsSaved;
use crate::sprite::{EquipmentSpriteDocuments, EquipmentSpriteOpen};

/// Write how items of an open sheet are drawn into the configs of its trees, all or none, and answer the files written
/// and the items `sections` as the files say once they are.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_items")]
pub(crate) async fn sprite_equipment_save_items(
  sheet_id: SessionId,
  renders: Vec<ItemRenderChange>,
  sections: Vec<String>,
  assets: State<'_, AssetMountState>,
  documents: State<'_, EquipmentSpriteDocuments>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<EquipmentItemsSaved> {
  let open: EquipmentSpriteOpen = documents.require(sheet_id)?.metadata.open.clone();
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Saving how items' icons are drawn", move || {
      let saved: EquipmentItemsSaved = open.save_renders(&assets, &renders, &sections)?;

      log::info!(
        "Saved how {} item(s) are drawn into {} file(s)",
        renders.len(),
        saved.files.len()
      );

      Ok(saved)
    })
    .await?
}
