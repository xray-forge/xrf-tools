use std::sync::Arc;

use image::{GenericImage, GenericImageView, Rgba, RgbaImage};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_math::Rect;

/// One rectangle of a texture's base level painted anew, over what the patches before it painted. Every patch reads the
/// level as it was before any of them, so a slot carried away and another carried into its place never read each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DdsBasePatch {
  /// Shows the pixels `from` held, from the column `x` and the row `y` on.
  Moved { from: Rect<u32>, x: u32, y: u32 },
  /// Leaves `rect` transparent.
  Cleared { rect: Rect<u32> },
  /// Shows `image` in place of what lies under it, unblended, from the column `x` and the row `y` on.
  Painted { image: Arc<RgbaImage>, x: u32, y: u32 },
}

impl DdsBasePatch {
  /// The pixels it paints.
  pub fn get_target(&self) -> Rect<u32> {
    match *self {
      Self::Moved { from, x, y } => Rect::new(x, y, from.width, from.height),
      Self::Cleared { rect } => rect,
      Self::Painted { ref image, x, y } => Rect::new(x, y, image.width(), image.height()),
    }
  }

  /// `image` with every one of `patches` painted over it, in order.
  ///
  /// # Errors
  ///
  /// Returns an error when a patch reads or paints outside `image`.
  pub fn paint(image: &RgbaImage, patches: &[Self]) -> XrfResult<RgbaImage> {
    Self::paint_sized(image, image.width(), image.height(), patches)
  }

  /// `image` cut or extended to `width` by `height` pixels from its top left, what it gains transparent, with every one
  /// of `patches` painted over it, in order. Each reads `image` as it was.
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

  /// Requires what it reads to lie on a level `width` by `height` pixels, and what it paints on one `target_width` by
  /// `target_height`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the rectangle that does not.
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
