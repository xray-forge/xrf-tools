use bytes::Bytes;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::transport::TransportResponse;

use crate::draft::EquipmentSheetDrafts;
use crate::request::SpriteEquipmentReadDraftImageRequest;

/// One image of the draft `session_id` holds, as a PNG, served as held.
pub(crate) async fn sprite_equipment_read_draft_image(
  app: AppHandle,
  request: SpriteEquipmentReadDraftImageRequest,
) -> TauriResult<TransportResponse> {
  let preview: Bytes = app
    .state::<EquipmentSheetDrafts>()
    .require(request.session_id)?
    .read_image(request.image_id)?;

  Ok(TransportResponse::png(preview))
}
