use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::Renderer;
use xrf_icon_renderer::IconPicture;
use xrf_image::RgbaImage;
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};

use crate::icon::VisualIcon;

/// Draws an icon of the model a viewport shows and writes it to `path`: a texture for a texture file name, else a PNG.
///
/// The picture is the one the `capture_icon` route returns for the same request. An icon written into an open directory
/// is visible to its next read.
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

      writes.stage_bytes(&path, &IconPicture::encode(&icon, &path)?)?;
      writes.publish(&assets, None)?;
      log::info!("Saved a model's icon: {}", path.display());

      Ok(())
    })
    .await?
}
