use bytes::Bytes;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::transport::TransportResponse;

use crate::picture::EquipmentPastedPictures;
use crate::request::SpriteEquipmentReadPastedPictureRequest;

/// A pasted picture held, as a PNG, served as held.
pub(crate) async fn sprite_equipment_read_pasted_picture(
  app: AppHandle,
  request: SpriteEquipmentReadPastedPictureRequest,
) -> TauriResult<TransportResponse> {
  let preview: Bytes = app
    .state::<EquipmentPastedPictures>()
    .require(request.session_id)?
    .preview
    .clone();

  Ok(TransportResponse::png(preview))
}
