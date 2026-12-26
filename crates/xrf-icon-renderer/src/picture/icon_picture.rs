use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use image::{ImageFormat as PictureFormat, RgbaImage};
use xrf_dds::{DdsPng, ImageFormat};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_renderer::{CaptureEvent, CaptureShot, ObjectPicture};
use xrf_texture::ImageFileWriter;

/// Receives the picture of an icon from its capture, and encodes it as a file.
pub struct IconPicture;

impl IconPicture {
  /// Interval at which a wait checks for a renderer failure, which the capture does not report.
  const LOOK: Duration = Duration::from_millis(100);

  /// Waits for the picture of a capture, until no event arrives for `stall` or `find_failure` returns why the renderer
  /// cannot draw.
  ///
  /// # Errors
  ///
  /// Returns the error that stopped the capture, an invalid one when the model shows nothing, and an internal error
  /// when the renderer fails, stops or sends nothing for `stall`.
  pub fn receive(
    events: &Receiver<CaptureEvent>,
    stall: Duration,
    find_failure: impl Fn() -> Option<String>,
  ) -> XrfResult<RgbaImage> {
    let mut icon: Option<RgbaImage> = None;
    let mut heard: Instant = Instant::now();

    loop {
      match events.recv_timeout(Self::LOOK.min(stall)) {
        Ok(CaptureEvent::Progress { .. }) => {}
        Ok(CaptureEvent::Shot {
          shot: CaptureShot::Object(shot),
          capture,
        }) => icon = Some(ObjectPicture::reduce(&shot, capture.read()?)?),
        Ok(CaptureEvent::Shot { .. }) => {
          return Err(XrfError::internal("An icon came back with another capture's shot"));
        }
        Ok(CaptureEvent::Finished) => {
          return icon.ok_or_else(|| XrfError::internal("The icon finished with no picture"));
        }
        Ok(CaptureEvent::Stopped { error }) => {
          return Err(error);
        }
        Err(RecvTimeoutError::Timeout) => {
          if let Some(failure) = find_failure() {
            return Err(XrfError::internal(format!("The renderer draws nothing: {failure}")));
          }

          if heard.elapsed() >= stall {
            return Err(XrfError::internal(format!(
              "The renderer drew no icon for {} seconds",
              stall.as_secs()
            )));
          }

          continue;
        }
        Err(RecvTimeoutError::Disconnected) => {
          return Err(XrfError::internal("The renderer stopped before the icon was drawn"));
        }
      }

      heard = Instant::now();
    }
  }

  /// Returns whether `path` has an extension an icon can be written as, `.dds` or `.png`.
  pub fn is_supported(path: &Path) -> bool {
    XrayExtension::Dds.matches_path(path) || XrayExtension::Png.matches_path(path)
  }

  /// Encodes `icon` for the file `path`: a `.dds` as a BC7 interface texture, anything else as a PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when the icon cannot be encoded.
  pub fn encode(icon: &RgbaImage, path: &Path) -> XrfResult<Vec<u8>> {
    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(icon, ImageFormat::BC7RgbaUnorm, ImageFileWriter::UI_MIPMAPS)?.write_to_bytes()
    } else {
      Self::encode_png(icon)
    }
  }

  /// Encodes `icon` as a PNG, which is lossless.
  ///
  /// # Errors
  ///
  /// Returns an error when the icon cannot be encoded.
  pub fn encode_png(icon: &RgbaImage) -> XrfResult<Vec<u8>> {
    Ok(DdsPng::encode(icon)?.bytes)
  }

  /// Decodes an icon from a PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when `bytes` are not a valid PNG.
  pub fn decode_png(bytes: &[u8]) -> XrfResult<RgbaImage> {
    image::load_from_memory_with_format(bytes, PictureFormat::Png)
      .map(|icon| icon.into_rgba8())
      .map_err(|error| XrfError::invalid(format!("An icon's PNG does not decode: {error}")))
  }
}
