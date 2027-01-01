use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_fs::StagedBatch;
use xrf_icon_renderer::IconPicture;
use xrf_image::RgbaImage;

/// Icon in the bytes of its file, not written yet.
pub(crate) struct EncodedIcon {
  path: PathBuf,
  bytes: Vec<u8>,
}

impl EncodedIcon {
  /// Encodes `icon` in the format that `path` names.
  ///
  /// # Errors
  ///
  /// Returns an error when the format is not known or takes no such picture.
  pub(crate) fn new(path: PathBuf, icon: &RgbaImage) -> XrfResult<Self> {
    Ok(Self {
      bytes: IconPicture::encode(icon, &path)?,
      path,
    })
  }

  /// Writes every icon of `icons`, creating their directories. None is put in place before all are written.
  ///
  /// # Errors
  ///
  /// Returns the error of the first icon that cannot be written, or put in place. Those put in place before it stay.
  pub(crate) fn write_all(icons: &[Self]) -> XrfResult {
    let batch: StagedBatch = StagedBatch::default();

    for Self { path, bytes } in icons {
      batch.stage_creating_directories(path, bytes)?;
    }

    Ok(batch.publish()?)
  }
}
