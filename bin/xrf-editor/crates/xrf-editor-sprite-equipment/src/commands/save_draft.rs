use std::path::PathBuf;
use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::draft::{EquipmentSheetDraft, EquipmentSheetDrafts};

/// Write the draft `session_id` holds to a file, a texture or a PNG as it is named, in place of one that is there.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_draft")]
pub(crate) async fn sprite_equipment_save_draft(
  session_id: SessionId,
  path: PathBuf,
  assets: State<'_, AssetMountState>,
  drafts: State<'_, EquipmentSheetDrafts>,
  execution: State<'_, ExecutionState>,
) -> TauriResult {
  let assets: AssetMountState = AssetMountState::clone(&assets);
  let draft: Arc<SessionSnapshot<EquipmentSheetDraft>> = drafts.require(session_id)?;

  execution
    .run_blocking("Saving an equipment sheet", move || -> TauriResult {
      draft.save(&path, &assets)?;
      log::info!("Saved equipment sheet: {}", path.display());

      Ok(())
    })
    .await?
}
