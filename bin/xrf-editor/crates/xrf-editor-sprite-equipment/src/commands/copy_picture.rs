use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_image::RgbaImage;

use crate::draft::EquipmentSheetDrafts;
use crate::picture::{CopiedPicture, EquipmentPastedPictures, EquipmentPictureSource, SystemClipboard};
use crate::request::SpriteEquipmentCopyRequest;
use crate::sprite::{EquipmentSpriteDocument, EquipmentSpriteDocuments};

/// Copies a picture shown on a sheet to the clipboard, pixel for pixel.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "copy_picture")]
pub(crate) async fn sprite_equipment_copy_picture(
  request: SpriteEquipmentCopyRequest,
  documents: State<'_, EquipmentSpriteDocuments>,
  drafts: State<'_, EquipmentSheetDrafts>,
  execution: State<'_, ExecutionState>,
  pictures: State<'_, EquipmentPastedPictures>,
) -> TauriResult {
  let image: CopiedPicture = match request.source {
    EquipmentPictureSource::Sheet { sheet_id, cells } => {
      let document: Arc<SessionSnapshot<EquipmentSpriteDocument>> = documents.require(sheet_id)?;

      CopiedPicture::Cut {
        png: document.preview.clone(),
        rect: cells.scaled(document.metadata.cell_size),
      }
    }
    EquipmentPictureSource::Draft { draft_id, image_id } => CopiedPicture::Whole {
      png: drafts.require(draft_id)?.read_image(image_id)?,
    },
    EquipmentPictureSource::Pasted { picture_id } => CopiedPicture::Decoded {
      image: Arc::clone(&pictures.require(picture_id)?.image),
    },
  };

  execution
    .run_blocking("Copying a picture of a sheet", move || -> TauriResult {
      let image: RgbaImage = image.decode()?;

      SystemClipboard::write_picture(&image)?;
      log::info!("Copied a picture of {}x{}", image.width(), image.height());

      Ok(())
    })
    .await?
}
