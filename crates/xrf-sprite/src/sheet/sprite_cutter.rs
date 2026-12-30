use std::io::Write;

use xrf_dds::{DdsFile, DdsMipmaps, ImageFormat};
use xrf_error::XrfResult;
use xrf_fs::{HostRelativePath, StagedTree};
use xrf_image::{GenericImageView, RgbaImage};
use xrf_math::Rect;
use xrf_texture::ImageFileWriter;

/// Cuts sprites out of a sheet into files of their own.
pub(crate) struct SpriteCutter<'a> {
  pub(crate) sheet: &'a RgbaImage,
  /// Staged files, put in place together when the run ends.
  pub(crate) outputs: &'a StagedTree,
  pub(crate) format: ImageFormat,
}

impl SpriteCutter<'_> {
  /// Returns whether the sheet holds the whole of `rect`.
  pub(crate) fn holds(&self, rect: Rect<u32>) -> bool {
    rect.is_within(self.sheet.width(), self.sheet.height())
  }

  /// Stages the pixels of `rect`, which must lie on the sheet, as the DDS file `relative` below the destination.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination refuses the path, or the file cannot be encoded or written.
  pub(crate) fn cut(&self, rect: Rect<u32>, relative: &HostRelativePath) -> XrfResult {
    // Unpacked sprites are only read back at their base level, so a mip chain would waste space.
    let sprite: DdsFile = ImageFileWriter::encode_dds(
      &self.sheet.view(rect.x, rect.y, rect.width, rect.height).to_image(),
      self.format,
      DdsMipmaps::Disabled,
    )?;

    let bytes: Vec<u8> = sprite.write_to_bytes()?;

    self.outputs.write_file(relative, |file| Ok(file.write_all(&bytes)?))
  }
}
