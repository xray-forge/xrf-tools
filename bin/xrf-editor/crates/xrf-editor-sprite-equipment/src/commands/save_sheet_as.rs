use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_sprite::EquipmentItemPicture;

use crate::draft::{EquipmentSheetDraft, EquipmentSheetDrafts};
use crate::picture::{EquipmentItemPaste, EquipmentPastedPictures};
use crate::request::SpriteEquipmentSaveAsRequest;
use crate::sprite::{EquipmentSpriteDocument, EquipmentSpriteDocuments};

/// Write an open sheet as it is edited to a file of its own, a texture or a PNG as it is named, in place of one that is
/// there; the open sheet and the configs stay as they are.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_sheet_as")]
pub(crate) async fn sprite_equipment_save_sheet_as(
  request: SpriteEquipmentSaveAsRequest,
  assets: State<'_, AssetMountState>,
  documents: State<'_, EquipmentSpriteDocuments>,
  drafts: State<'_, EquipmentSheetDrafts>,
  execution: State<'_, ExecutionState>,
  pasted: State<'_, EquipmentPastedPictures>,
) -> TauriResult {
  let document: Arc<SessionSnapshot<EquipmentSpriteDocument>> = documents.require(request.sheet_id)?;
  let draft: Option<Arc<SessionSnapshot<EquipmentSheetDraft>>> =
    request.draft_id.map(|id| drafts.require(id)).transpose()?;
  let pictures: Vec<EquipmentItemPicture> = EquipmentItemPaste::list_pictures(&request.pastes, &pasted)?;
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Saving an equipment sheet as a file", move || -> TauriResult {
      document.save_as(&assets, &request, draft.as_deref().map(|it| &**it), pictures)?;
      log::info!("Saved equipment sheet as: {}", request.path.display());

      Ok(())
    })
    .await?
}
