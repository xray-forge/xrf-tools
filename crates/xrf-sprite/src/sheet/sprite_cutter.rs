use image::{GenericImageView, RgbaImage};
use xrf_dds::{DdsFile, DdsMipmaps, ImageFormat};
use xrf_error::XrfResult;
use xrf_fs::{HostDestination, HostRelativePath, StagedBatch};
use xrf_texture::ImageFileWriter;

use crate::sheet::SpriteRect;

/// Cuts sprites out of a sheet into files of their own.
pub(crate) struct SpriteCutter<'a> {
  pub(crate) sheet: &'a RgbaImage,
  pub(crate) destination: &'a HostDestination,
  /// Where each sprite waits until the run puts them all in place.
  pub(crate) outputs: &'a StagedBatch,
  pub(crate) format: ImageFormat,
}

impl SpriteCutter<'_> {
  /// Whether the sheet holds the whole of `rect`.
  pub(crate) fn holds(&self, rect: SpriteRect) -> bool {
    rect.is_within(self.sheet.width(), self.sheet.height())
  }

  /// Stages what `rect` holds, which the sheet must, as the DDS file `relative` names below the destination.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination refuses the path, or when the file cannot be encoded or written.
  pub(crate) fn cut(&self, rect: SpriteRect, relative: &HostRelativePath) -> XrfResult {
    // Unpacked sprites are packing input read at their base level, so a mip chain would only cost space.
    let sprite: DdsFile = ImageFileWriter::encode_dds(
      &self.sheet.view(rect.x, rect.y, rect.w, rect.h).to_image(),
      self.format,
      DdsMipmaps::Disabled,
    )?;

    self
      .outputs
      .stage(&self.destination.prepare_file(relative)?, &sprite.write_to_bytes()?)?;

    Ok(())
  }
}
