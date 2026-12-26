use std::path::Path;
use std::sync::Arc;

use image::RgbaImage;
use xrf_dds::DdsBasePatch;
use xrf_error::XrfResult;
use xrf_math::Rect;
use xrf_texture::{ImageAlpha, ImageFit};

use crate::equipment::EquipmentSprite;

/// Picture given to an item in place of the one its slot shows.
///
/// It is painted unblended over the sheet wherever the item lies, so it moves with the item.
#[derive(Clone, Debug)]
pub struct EquipmentItemPicture {
  pub section: String,
  pub image: Arc<RgbaImage>,
}

impl EquipmentItemPicture {
  /// Fits `image` into `width` by `height` pixels.
  ///
  /// An image of another size is scaled whole and centred on transparency, its colours weighted by their coverage.
  /// `source` names it in the log.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`ImageFit::fit_to_bounds`].
  pub fn fit(image: RgbaImage, width: u32, height: u32, source: &Path) -> XrfResult<RgbaImage> {
    ImageFit::fit_to_bounds(image, width, height, ImageAlpha::Coverage, source)
  }

  /// Returns the patches that paint `pictures` in order, each fitted into the cells of its item.
  ///
  /// The items lie as in `laid`, on a sheet whose cells span `density` pixels.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::fit`].
  pub fn list_patches(pictures: &[Self], laid: &[EquipmentSprite], density: u32) -> XrfResult<Vec<DdsBasePatch>> {
    let mut patches: Vec<DdsBasePatch> = Vec::new();

    for picture in pictures {
      for sprite in laid.iter().filter(|sprite| sprite.section == picture.section) {
        patches.push(picture.to_patch(sprite.cells.scaled(density))?);
      }
    }

    Ok(patches)
  }

  /// Returns the patch that paints the picture over the pixels of `rect`.
  fn to_patch(&self, rect: Rect<u32>) -> XrfResult<DdsBasePatch> {
    let image: Arc<RgbaImage> = if self.image.dimensions() == (rect.width, rect.height) {
      Arc::clone(&self.image)
    } else {
      Arc::new(Self::fit(
        RgbaImage::clone(&self.image),
        rect.width,
        rect.height,
        Path::new(&self.section),
      )?)
    };

    Ok(DdsBasePatch::Painted {
      image,
      x: rect.x,
      y: rect.y,
    })
  }
}
