use std::path::Path;
use std::sync::Arc;

use image::RgbaImage;
use xrf_dds::DdsBasePatch;
use xrf_error::XrfResult;
use xrf_math::Rect;
use xrf_texture::{ImageAlpha, ImageFit};

use crate::equipment::EquipmentSprite;

/// A picture a person gave an item in place of the one its slot shows, as a picture pasted over the slot: painted
/// unblended over whatever the sheet shows, wherever the item lies, so it goes with the item as it is laid elsewhere.
#[derive(Clone, Debug)]
pub struct EquipmentItemPicture {
  pub section: String,
  pub image: Arc<RgbaImage>,
}

impl EquipmentItemPicture {
  /// `image` made `width` by `height` pixels: as it is where it is that size, else scaled whole to fit and centred,
  /// transparent around it, its colours weighed by their coverage. `source` names it in the log.
  ///
  /// # Errors
  ///
  /// As [`ImageFit::fit_to_bounds`].
  pub fn fit(image: RgbaImage, width: u32, height: u32, source: &Path) -> XrfResult<RgbaImage> {
    ImageFit::fit_to_bounds(image, width, height, ImageAlpha::Coverage, source)
  }

  /// How `pictures` paint a sheet whose items lie as `laid` and whose cells span `density` pixels: each, in order, over
  /// the cells of its item, scaled to their pixels.
  ///
  /// # Errors
  ///
  /// As [`Self::fit`].
  pub fn list_patches(pictures: &[Self], laid: &[EquipmentSprite], density: u32) -> XrfResult<Vec<DdsBasePatch>> {
    let mut patches: Vec<DdsBasePatch> = Vec::new();

    for picture in pictures {
      for sprite in laid.iter().filter(|sprite| sprite.section == picture.section) {
        patches.push(picture.to_patch(sprite.cells.scaled(density))?);
      }
    }

    Ok(patches)
  }

  /// The patch painting it over the pixels of `rect`.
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
