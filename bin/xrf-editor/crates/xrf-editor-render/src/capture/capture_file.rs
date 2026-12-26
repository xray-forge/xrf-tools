use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::Duration;

use image::{ImageFormat, RgbaImage};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_error::XrfResult;
use xrf_fs::StagedFile;
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy};

use crate::renderer::RenderAnswer;

/// Writes frames read back from the renderer as PNG files.
pub struct CaptureFile;

impl CaptureFile {
  /// Longest wait for the next frame; a minimised or hidden viewport draws none.
  const TIMEOUT: Duration = Duration::from_secs(5);

  /// Waits for the read-back frame in `answer` and writes it to `path` as a PNG.
  ///
  /// `missing` is the error message when no frame comes back.
  ///
  /// # Errors
  ///
  /// Returns an error when no frame comes back, or when it cannot be encoded or written.
  pub async fn save(
    execution: &ExecutionState,
    answer: Receiver<XrfResult<RenderCaptureCopy>>,
    path: PathBuf,
    missing: String,
  ) -> TauriResult {
    let copy: RenderCaptureCopy = RenderAnswer::await_answer(answer, Self::TIMEOUT, missing).await??;

    execution
      .run_blocking("Saving a viewport's capture", move || -> TauriResult {
        let capture: RenderCapture = copy.read()?;
        let image: RgbaImage = RgbaImage::from_raw(capture.width, capture.height, capture.pixels)
          .ok_or_else(|| "The capture's pixels do not fill its size".to_string())?;

        Self::write_png(&image, &path, "capture")
      })
      .await?
  }

  /// Writes `picture` to `path` as a PNG, regardless of the path's extension.
  ///
  /// The picture is encoded before the file is written, so a failure leaves no partial file. `name` names the picture
  /// in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the picture cannot be encoded or written.
  pub fn write_png(picture: &RgbaImage, path: &Path, name: &str) -> TauriResult {
    let png: Vec<u8> = Self::encode_png(picture, name)?;

    StagedFile::write(path, &png).map_err(|error| format!("Failed to write {name} '{}': {error}", path.display()))
  }

  /// Encodes `picture` as a PNG; `name` names the picture in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the picture cannot be encoded.
  pub fn encode_png(picture: &RgbaImage, name: &str) -> TauriResult<Vec<u8>> {
    let mut png: Vec<u8> = Vec::new();

    picture
      .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
      .map_err(|error| format!("Failed to encode {name}: {error}"))?;

    Ok(png)
  }
}
