use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use image::{ImageFormat as PictureFormat, RgbaImage};
use xrf_dds::{DdsPng, ImageFormat};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_renderer::{CaptureEvent, CaptureShot, ObjectPicture};
use xrf_texture::ImageFileWriter;

/// The picture of an icon: received from the capture drawing it, and encoded as the file it is kept in.
pub struct IconPicture;

impl IconPicture {
  /// How often a wait looks whether the renderer failed, which no capture tells.
  const LOOK: Duration = Duration::from_millis(100);

  /// Receives the picture from what its capture tells, given up once nothing is told for `stall` or `find_failure`
  /// says why the renderer draws nothing.
  ///
  /// # Errors
  ///
  /// Returns what stopped the capture, an invalid error where it is the model that shows nothing; an internal one where
  /// the renderer fails or goes silent.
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

  /// Whether `path` names a file an icon is written as: a `.dds` or a `.png`.
  pub fn is_supported(path: &Path) -> bool {
    XrayExtension::Dds.matches_path(path) || XrayExtension::Png.matches_path(path)
  }

  /// `icon` as the file `path` names: a `.dds` as the texture an item's icon is read from, anything else as a PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be encoded.
  pub fn encode(icon: &RgbaImage, path: &Path) -> XrfResult<Vec<u8>> {
    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(icon, ImageFormat::BC7RgbaUnorm, ImageFileWriter::UI_MIPMAPS)?.write_to_bytes()
    } else {
      Self::encode_png(icon)
    }
  }

  /// `icon` as a PNG, which loses nothing of it.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be encoded.
  pub fn encode_png(icon: &RgbaImage) -> XrfResult<Vec<u8>> {
    Ok(DdsPng::encode(icon)?.bytes)
  }

  /// The icon a PNG holds.
  ///
  /// # Errors
  ///
  /// Returns an error when `bytes` are no PNG that decodes.
  pub fn decode_png(bytes: &[u8]) -> XrfResult<RgbaImage> {
    image::load_from_memory_with_format(bytes, PictureFormat::Png)
      .map(|icon| icon.into_rgba8())
      .map_err(|error| XrfError::invalid(format!("An icon's PNG does not decode: {error}")))
  }
}
