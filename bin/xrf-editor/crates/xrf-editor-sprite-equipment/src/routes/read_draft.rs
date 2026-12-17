use bytes::Bytes;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::transport::TransportResponse;

use crate::draft::EquipmentSheetDrafts;
use crate::request::SpriteEquipmentReadDraftRequest;

/// The draft `session_id` holds, as the PNG it is shown by, served as held.
pub(crate) async fn sprite_equipment_read_draft(
  app: AppHandle,
  request: SpriteEquipmentReadDraftRequest,
) -> TauriResult<TransportResponse> {
  let preview: Bytes = app
    .state::<EquipmentSheetDrafts>()
    .require(request.session_id)?
    .preview
    .clone();

  Ok(TransportResponse::png(preview))
}
