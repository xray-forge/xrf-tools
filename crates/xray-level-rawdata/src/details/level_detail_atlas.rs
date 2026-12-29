use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::build::level_build_details::LevelBuildDetails;
use crate::details::level_detail_cell::LevelDetailCell;
use crate::details::level_detail_cell_span::LevelDetailCellSpan;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Detail atlas of a level, `build_details.dds`: the planted objects' textures merged by
/// `CImageManager::CreateMergedTexture`, each at its own size on a pixel corner, turned or not.
pub(crate) struct LevelDetailAtlas {
  image: RgbaImage,
}

impl LevelDetailAtlas {
  /// Largest distance of a place's corner or size from a whole pixel, for single-precision rounding.
  pub(crate) const PIXEL_TOLERANCE: f32 = 0.05;

  /// Reads `build_details.dds` at its full size.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is not a DDS that decodes.
  pub(crate) fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Ok(Self {
      image: DdsFile::read_from_vec(bytes)?.decode_rgba(0)?,
    })
  }

  /// Returns the width and height in pixels.
  pub(crate) fn get_size(&self) -> (u32, u32) {
    self.image.dimensions()
  }

  /// Returns the pixels that `place` covers, or `None` where they are not whole pixels inside the atlas.
  pub(crate) fn get_cell(&self, place: &LevelBuildAtlasPlace) -> Option<LevelDetailCell> {
    let (width, height) = self.get_size();

    Some(LevelDetailCell {
      x: Self::get_span(place.offset.x, place.scale.x, width)?,
      y: Self::get_span(place.offset.y, place.scale.y, height)?,
    })
  }

  /// Cuts texture `name` back out of the atlas at `place`, unturned and at the size it spans there.
  ///
  /// It is encoded as the atlas is, and stands in for the library object's own texture.
  ///
  /// # Errors
  ///
  /// Returns an error when the place is not whole pixels inside the atlas, or the texture does not encode.
  pub(crate) fn cut(&self, name: &str, place: &LevelBuildAtlasPlace) -> XrfResult<LevelSceneTextureFile> {
    let (atlas_width, atlas_height) = self.get_size();
    let LevelDetailCell { x, y } = self.get_cell(place).ok_or_else(|| {
      XrfError::invalid(format!(
        "Texture '{name}' stands at no whole pixels inside the {atlas_width} by {atlas_height} detail atlas"
      ))
    })?;
    let (width, height) = if place.is_rotated {
      (y.length, x.length)
    } else {
      (x.length, y.length)
    };
    let texture: RgbaImage = RgbaImage::from_fn(width, height, |texture_x, texture_y| {
      let (along_x, along_y) = if place.is_rotated {
        (texture_y, texture_x)
      } else {
        (texture_x, texture_y)
      };

      // Each span ends inside the atlas, so the pixel exists.
      *self.image.get_pixel(x.start + along_x, y.start + along_y)
    });

    Ok(LevelSceneTextureFile {
      name: String::from(name),
      bytes: LevelBuildDetails::encode(&texture)?,
      is_stand_in: true,
    })
  }

  /// Returns the pixels covered along a side of `size`, or `None` unless both ends are whole pixels inside it and the
  /// span is not empty.
  fn get_span(offset: f32, scale: f32, size: u32) -> Option<LevelDetailCellSpan> {
    let start: u32 = Self::get_pixels(offset, size)?;
    let length: u32 = Self::get_pixels(scale, size)?;

    (length > 0 && u64::from(start) + u64::from(length) <= u64::from(size))
      .then_some(LevelDetailCellSpan { start, length })
  }

  /// Converts a fraction of `size` to whole pixels, or returns `None` when it is not within rounding of a whole number.
  fn get_pixels(fraction: f32, size: u32) -> Option<u32> {
    let pixels: f32 = fraction * size as f32;
    let whole: f32 = pixels.round();

    (whole >= 0.0 && (pixels - whole).abs() <= Self::PIXEL_TOLERANCE).then_some(whole as u32)
  }
}
