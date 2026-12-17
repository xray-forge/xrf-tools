use std::path::PathBuf;

use image::RgbaImage;
use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::Renderer;
use xrf_icon_renderer::IconPicture;
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};

use crate::icon::VisualIcon;

/// Take an icon of the model a viewport shows and write it to a file, a texture where the file is named as one, else a
/// PNG; one landing in an open folder is there for its next read. It is the picture `capture_icon` answers: one request
/// draws one picture.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_icon")]
pub(crate) async fn visuals_save_icon(
  renderer: State<'_, Renderer>,
  execution: State<'_, ExecutionState>,
  assets: State<'_, AssetMountState>,
  viewport: RenderViewportId,
  capture: RenderObjectCapture,
  path: PathBuf,
) -> TauriResult {
  let assets: AssetMountState = assets.inner().clone();
  let icon: RgbaImage = VisualIcon::take(&renderer, viewport, capture).await?;

  execution
    .run_blocking("Saving a model's icon", move || -> TauriResult {
      let mut writes: AssetWrites = AssetWrites::default();

      writes.stage_bytes(
        &path,
        &IconPicture::encode(&icon, &path).map_err(|error| error.to_string())?,
      )?;
      writes.publish(&assets, None)?;
      log::info!("Saved a model's icon: {}", path.display());

      Ok(())
    })
    .await?
}
