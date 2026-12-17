use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use image::RgbaImage;
use xrf_dds::ImageFormat;
use xrf_editor_core::TauriResult;
use xrf_editor_render::{CaptureFile, Renderer};
use xrf_extension::XrayExtension;
use xrf_renderer::{CaptureEvent, CaptureShot, ObjectPicture};
use xrf_renderer_contract::{RenderObjectCapture, RenderViewportId};
use xrf_texture::ImageFileWriter;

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

    tauri::async_runtime::spawn_blocking(move || Self::receive(&events, Self::STALL))
      .await
      .map_err(|error| format!("The icon was not waited for: {error}"))?
  }

  /// `icon` as the file `path` names: a `.dds` as the texture an item's icon is read from, anything else as a PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be encoded.
  pub fn encode(icon: &RgbaImage, path: &Path) -> TauriResult<Vec<u8>> {
    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(icon, ImageFormat::BC7RgbaUnorm, ImageFileWriter::UI_MIPMAPS)
        .and_then(|texture| texture.write_to_bytes())
        .map_err(|error| format!("Failed to encode icon '{}': {error}", path.display()))
    } else {
      CaptureFile::encode_png(icon, "icon")
    }
  }

  /// Receives the icon from what its capture tells, given up once nothing is told for `stall`.
  pub(crate) fn receive(events: &Receiver<CaptureEvent>, stall: Duration) -> TauriResult<RgbaImage> {
    let mut icon: Option<RgbaImage> = None;

    loop {
      match events.recv_timeout(stall) {
        Ok(CaptureEvent::Progress { .. }) => {}
        Ok(CaptureEvent::Shot {
          shot: CaptureShot::Object(shot),
          capture,
        }) => icon = Some(ObjectPicture::reduce(&shot, capture).map_err(|error| error.to_string())?),
        Ok(CaptureEvent::Shot { .. }) => return Err("An icon came back with another capture's shot".to_string()),
        Ok(CaptureEvent::Finished) => return icon.ok_or_else(|| "The icon finished with no picture".to_string()),
        Ok(CaptureEvent::Stopped { error }) => return Err(format!("The icon was not drawn: {error}")),
        Err(RecvTimeoutError::Timeout) => {
          return Err(format!("The renderer drew no icon for {} seconds", stall.as_secs()));
        }
        Err(RecvTimeoutError::Disconnected) => {
          return Err("The renderer stopped before the icon was drawn".to_string());
        }
      }
    }
  }
}
