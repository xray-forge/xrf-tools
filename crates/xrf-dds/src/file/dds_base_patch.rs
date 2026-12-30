use std::sync::Arc;

use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_image::{GenericImage, GenericImageView, Rgba, RgbaImage};
use xrf_math::Rect;

/// Change to one rectangle of a texture's base level, painted over the patches before it.
///
/// Every patch reads the level as it was before any of them, so two slots can swap places.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DdsBasePatch {
  /// Copies the pixels of `from` to the column `x` and the row `y`.
  Moved { from: Rect<u32>, x: u32, y: u32 },
  /// Makes `rect` transparent.
  Cleared { rect: Rect<u32> },
  /// Replaces the pixels at the column `x` and the row `y` with `image`, unblended.
  Painted { image: Arc<RgbaImage>, x: u32, y: u32 },
}

impl DdsBasePatch {
  /// Returns the rectangle it paints.
  pub fn get_target(&self) -> Rect<u32> {
    match *self {
      Self::Moved { from, x, y } => Rect::new(x, y, from.width, from.height),
      Self::Cleared { rect } => rect,
      Self::Painted { ref image, x, y } => Rect::new(x, y, image.width(), image.height()),
    }
  }

  /// Returns `image` with `patches` painted over it in order.
  ///
  /// # Errors
  ///
  /// Returns an error when a patch reads or paints outside `image`.
  pub fn paint(image: &RgbaImage, patches: &[Self]) -> XrfResult<RgbaImage> {
    Self::paint_sized(image, image.width(), image.height(), patches)
  }

  /// Returns `image` cut or extended from its top left to `width` by `height` pixels, with `patches` painted over it.
  ///
  /// Any new area is transparent, and each patch reads `image` as it was.
  ///
  /// # Errors
  ///
  /// Returns an error when a patch reads outside `image` or paints outside the new size.
  pub fn paint_sized(image: &RgbaImage, width: u32, height: u32, patches: &[Self]) -> XrfResult<RgbaImage> {
    let mut painted: RgbaImage = RgbaImage::new(width, height);

    painted
      .copy_from(
        &*image.view(0, 0, image.width().min(width), image.height().min(height)),
        0,
        0,
      )
      .map_invalid_err()?;

    for patch in patches {
      patch.require_within(image.width(), image.height(), width, height)?;

      match *patch {
        Self::Moved { from, x, y } => painted
          .copy_from(&*image.view(from.x, from.y, from.width, from.height), x, y)
          .map_invalid_err()?,
        Self::Painted {
          image: ref picture,
          x,
          y,
        } => painted.copy_from(&**picture, x, y).map_invalid_err()?,
        Self::Cleared { rect } => {
          for row in rect.y..rect.get_bottom() {
            for column in rect.x..rect.get_right() {
              painted.put_pixel(column, row, Rgba([0; 4]));
            }
          }
        }
      }
    }

    Ok(painted)
  }

  /// Requires the patch to read within a level of `width` by `height` pixels and to paint within `target_width` by
  /// `target_height`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the rectangle that lies outside.
  pub(crate) fn require_within(&self, width: u32, height: u32, target_width: u32, target_height: u32) -> XrfResult {
    let read: Option<Rect<u32>> = match *self {
      Self::Moved { from, .. } => Some(from),
      Self::Cleared { .. } | Self::Painted { .. } => None,
    };

    for (rect, (width, height)) in [
      (Some(self.get_target()), (target_width, target_height)),
      (read, (width, height)),
    ] {
      if let Some(rect) = rect
        && !rect.is_within(width, height)
      {
        return Err(XrfError::invalid(format!(
          "{rect:?} does not lie on a level of {width}x{height} pixels"
        )));
      }
    }

    Ok(())
  }
}
