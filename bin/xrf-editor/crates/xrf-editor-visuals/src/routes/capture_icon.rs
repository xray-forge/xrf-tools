use bytes::Bytes;
use tauri::{AppHandle, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::transport::TransportResponse;
use xrf_editor_render::{CaptureFile, Renderer};
use xrf_image::RgbaImage;

use crate::icon::VisualIcon;
use crate::request::VisualsCaptureIconRequest;

/// Returns an icon of the model a viewport shows, as a PNG with its coverage in alpha.
///
/// It is no job: it takes a moment, and the page requests the next one after each edit settles.
pub(crate) async fn visuals_capture_icon(
  app: AppHandle,
  request: VisualsCaptureIconRequest,
) -> TauriResult<TransportResponse> {
  let VisualsCaptureIconRequest { viewport, capture } = request;
  let icon: RgbaImage = VisualIcon::take(&app.state::<Renderer>(), viewport, capture).await?;
  let png: Vec<u8> = app
    .state::<ExecutionState>()
    .run_blocking("Encoding a model's icon", move || {
      CaptureFile::encode_png(&icon, "icon")
    })
    .await??;

  Ok(TransportResponse::png(Bytes::from(png)))
}
