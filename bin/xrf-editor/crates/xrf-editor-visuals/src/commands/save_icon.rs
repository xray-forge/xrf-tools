use std::path::PathBuf;

use image::RgbaImage;
use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::{CaptureFile, Renderer};
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};

use crate::icon::VisualIcon;

/// Take an icon of the model a viewport shows and write it to a PNG file, as `capture_icon` answers it: one request
/// draws one picture.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_icon")]
pub(crate) async fn visuals_save_icon(
  renderer: State<'_, Renderer>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
  capture: RenderObjectCapture,
  path: PathBuf,
) -> TauriResult {
  let icon: RgbaImage = VisualIcon::take(&renderer, viewport, capture).await?;

  execution
    .run_blocking("Saving a model's icon", move || -> TauriResult {
      CaptureFile::write_png(&icon, &path, "icon")?;
      log::info!("Saved a model's icon: {}", path.display());

      Ok(())
    })
    .await?
}
