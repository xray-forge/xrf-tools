use bytes::Bytes;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::transport::TransportResponse;

use crate::request::SpriteEquipmentReadPreviewRequest;
use crate::sprite::EquipmentSpriteDocuments;

/// Serves the picture of an open sheet as a PNG.
pub(crate) async fn sprite_equipment_read_preview(
  app: AppHandle,
  request: SpriteEquipmentReadPreviewRequest,
) -> TauriResult<TransportResponse> {
  let preview: Bytes = app
    .state::<EquipmentSpriteDocuments>()
    .require(request.session_id)?
    .preview
    .clone();

  Ok(TransportResponse::png(preview))
}
