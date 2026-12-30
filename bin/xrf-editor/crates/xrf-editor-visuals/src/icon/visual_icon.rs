use std::sync::mpsc::Receiver;
use std::time::Duration;

use xrf_editor_core::TauriResult;
use xrf_editor_render::Renderer;
use xrf_icon_renderer::IconPicture;
use xrf_image::RgbaImage;
use xrf_renderer::CaptureEvent;
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};

/// Icon of the model a viewport shows, cut out of its background.
pub struct VisualIcon;

impl VisualIcon {
  /// Longest silence of the renderer before an icon is given up; the first icon waits for its pipelines.
  const STALL: Duration = Duration::from_secs(30);

  /// Draws the icon `capture` describes, with the model posed as in `viewport`.
  ///
  /// The wait runs on a blocking thread.
  ///
  /// # Errors
  ///
  /// Returns an error when the renderer refuses or stops the capture or stays silent for too long, or the model shows
  /// nothing.
  pub async fn take(
    renderer: &Renderer,
    viewport: RenderViewportId,
    capture: RenderObjectCapture,
  ) -> TauriResult<RgbaImage> {
    let events: Receiver<CaptureEvent> = renderer.capture_object(viewport, capture);

    // No failure check is passed, since the viewport's own page is told when the renderer fails.
    tauri::async_runtime::spawn_blocking(move || IconPicture::receive(&events, Self::STALL, || None))
      .await
      .map_err(|error| format!("The icon was not waited for: {error}"))?
      .map_err(|error| error.to_string())
  }
}
