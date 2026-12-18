use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_sprite::EquipmentItemPicture;

use crate::draft::{EquipmentSheetDraft, EquipmentSheetDrafts};
use crate::items::EquipmentItemsSaved;
use crate::picture::{EquipmentItemPaste, EquipmentPastedPictures};
use crate::request::SpriteEquipmentSaveRequest;
use crate::sprite::{EquipmentSpriteDocument, EquipmentSpriteDocuments};

/// Write an open sheet as it is edited, all or none: how its items are drawn and where they lie into the configs of
/// its trees, and the sheet itself where its pictures or slots change. Answers the files written and the items asked
/// for as the files say once they are.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_items")]
pub(crate) async fn sprite_equipment_save_items(
  request: SpriteEquipmentSaveRequest,
  assets: State<'_, AssetMountState>,
  documents: State<'_, EquipmentSpriteDocuments>,
  drafts: State<'_, EquipmentSheetDrafts>,
  execution: State<'_, ExecutionState>,
  pasted: State<'_, EquipmentPastedPictures>,
) -> TauriResult<EquipmentItemsSaved> {
  let document: Arc<SessionSnapshot<EquipmentSpriteDocument>> = documents.require(request.sheet_id)?;
  let draft: Option<Arc<SessionSnapshot<EquipmentSheetDraft>>> =
    request.draft_id.map(|id| drafts.require(id)).transpose()?;
  let pictures: Vec<EquipmentItemPicture> = EquipmentItemPaste::list_pictures(&request.pastes, &pasted)?;
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Saving an equipment sheet and its items", move || {
      let saved: EquipmentItemsSaved = document.save(&assets, &request, draft.as_deref().map(|it| &**it), pictures)?;

      log::info!(
        "Saved {} look(s) and {} place(s) of items into {} file(s)",
        request.renders.len(),
        request.edits.places.len(),
        saved.files.len()
      );

      Ok(saved)
    })
    .await?
}
