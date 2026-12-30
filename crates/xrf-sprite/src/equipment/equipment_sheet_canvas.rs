use std::sync::Arc;

use xrf_dds::{DdsBasePatch, DdsFile, DdsMetadata, ImageFormat};
use xrf_error::XrfResult;
use xrf_image::RgbaImage;
use xrf_texture::ImageFileWriter;

/// Equipment sheet a pack draws icons on: the one it replaces, or an empty one.
pub(crate) struct EquipmentSheetCanvas {
  /// Sheet the icons are drawn over.
  replaced: Option<DdsFile>,
  pub(crate) width: u32,
  pub(crate) height: u32,
  /// Slots that a new sheet leaves empty, since no item in them declares an icon.
  pub(crate) empty_count: u32,
  icons: Vec<DdsBasePatch>,
}

impl EquipmentSheetCanvas {
  /// Creates a canvas over `replaced`, extended where it does not hold `size`, a width and height in pixels.
  pub(crate) fn new(replaced: Option<DdsFile>, size: (u32, u32)) -> Self {
    let (width, height): (u32, u32) = replaced.as_ref().map_or(size, |file| {
      let metadata: DdsMetadata = file.metadata();

      (metadata.width.max(size.0), metadata.height.max(size.1))
    });

    Self {
      replaced,
      width,
      height,
      empty_count: 0,
      icons: Vec::new(),
    }
  }

  /// Returns whether the icons are drawn over a sheet that was there.
  pub(crate) const fn is_update(&self) -> bool {
    self.replaced.is_some()
  }

  /// Draws an icon with its top left at `x` and `y`, over those before it.
  pub(crate) fn draw(&mut self, image: Arc<RgbaImage>, x: u32, y: u32) {
    self.icons.push(DdsBasePatch::Painted { image, x, y });
  }

  /// Encodes the sheet.
  ///
  /// A replaced sheet of one level keeps its format, and every block that no icon changes. One with mip levels, or in a
  /// layout the encoder does not write, is encoded anew in `format` with one level, as a new sheet is.
  ///
  /// # Errors
  ///
  /// Returns an error when an icon lies off the sheet, or the pixels cannot be decoded or encoded.
  pub(crate) fn encode(&self, format: ImageFormat) -> XrfResult<DdsFile> {
    let base: RgbaImage = match &self.replaced {
      Some(file) => {
        if let Ok(patched) = file.patch_base_sized(self.width, self.height, &self.icons) {
          return Ok(patched);
        }

        file.decode_rgba(0)?
      }
      None => RgbaImage::new(self.width, self.height),
    };

    ImageFileWriter::encode_dds(
      &DdsBasePatch::paint_sized(&base, self.width, self.height, &self.icons)?,
      format,
      ImageFileWriter::UI_MIPMAPS,
    )
  }
}
