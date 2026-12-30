use std::path::Path;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionOpening;
use xrf_image::RgbaImage;
use xrf_sprite::EquipmentItemPicture;

use crate::picture::{
  EquipmentPastedPicture, EquipmentPastedPictureMetadata, EquipmentPastedPictures, SystemClipboard,
};
use crate::request::SpriteEquipmentPasteRequest;

/// Holds the clipboard's picture, fitted whole and centred in the requested slot size, and returns its original size.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "paste_picture")]
pub(crate) async fn sprite_equipment_paste_picture(
  request: SpriteEquipmentPasteRequest,
  execution: State<'_, ExecutionState>,
  pictures: State<'_, EquipmentPastedPictures>,
) -> TauriResult<EquipmentPastedPictureMetadata> {
  let opening: SessionOpening<EquipmentPastedPicture> = pictures.begin_open(request.session_id)?;

  execution
    .run_blocking("Pasting a picture over a slot", move || {
      let image: RgbaImage = SystemClipboard::read_picture()?;
      let metadata: EquipmentPastedPictureMetadata = EquipmentPastedPictureMetadata {
        width: image.width(),
        height: image.height(),
      };
      let fitted: RgbaImage =
        EquipmentItemPicture::fit(image, request.width, request.height, Path::new("the clipboard"))?;

      opening.commit(EquipmentPastedPicture::new(fitted)?)?;
      log::info!(
        "Pasted a picture of {}x{} over a slot of {}x{}",
        metadata.width,
        metadata.height,
        request.width,
        request.height
      );

      Ok(metadata)
    })
    .await?
}
