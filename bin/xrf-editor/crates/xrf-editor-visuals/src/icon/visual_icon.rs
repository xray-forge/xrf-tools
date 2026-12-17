use std::sync::mpsc::Receiver;
use std::time::Duration;

use image::RgbaImage;
use xrf_editor_core::TauriResult;
use xrf_editor_render::Renderer;
use xrf_icon_renderer::IconPicture;
use xrf_renderer::CaptureEvent;
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};

/// An icon of the model a viewport shows, cut out of its background.
pub struct VisualIcon;

impl VisualIcon {
  /// How long the renderer may say nothing of an icon before it is given up: the first one waits for its pipelines.
  const STALL: Duration = Duration::from_secs(30);

  /// Takes the icon `capture` asks for of the model `viewport` shows, standing as the viewport poses it; waited for on
  /// a thread of its own.
  ///
  /// # Errors
  ///
  /// Returns an error where the renderer refuses the capture, stops it or goes silent.
  pub async fn take(
    renderer: &Renderer,
    viewport: RenderViewportId,
    capture: RenderObjectCapture,
  ) -> TauriResult<RgbaImage> {
    let events: Receiver<CaptureEvent> = renderer.capture_object(viewport, capture);

    // The viewport's page is told itself of a renderer that fails.
    tauri::async_runtime::spawn_blocking(move || IconPicture::receive(&events, Self::STALL, || None))
      .await
      .map_err(|error| format!("The icon was not waited for: {error}"))?
      .map_err(|error| error.to_string())
  }
}
