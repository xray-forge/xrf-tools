use image::{GenericImage, GenericImageView, Rgba, RgbaImage};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_math::Rect;

/// One rectangle of a texture's base level painted anew, over what the patches before it painted. Every patch reads the
/// level as it was before any of them, so a slot carried away and another carried into its place never read each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DdsBasePatch {
  /// Shows the pixels `from` held, from the column `x` and the row `y` on.
  Moved { from: Rect<u32>, x: u32, y: u32 },
  /// Leaves `rect` transparent.
  Cleared { rect: Rect<u32> },
}

impl DdsBasePatch {
  /// The pixels it paints.
  pub fn get_target(&self) -> Rect<u32> {
    match *self {
      Self::Moved { from, x, y } => Rect::new(x, y, from.width, from.height),
      Self::Cleared { rect } => rect,
    }
  }

  /// `image` with every one of `patches` painted over it, in order.
  ///
  /// # Errors
  ///
  /// Returns an error when a patch reads or paints outside `image`.
  pub fn paint(image: &RgbaImage, patches: &[Self]) -> XrfResult<RgbaImage> {
    let mut painted: RgbaImage = image.clone();

    for patch in patches {
      patch.require_within(image.width(), image.height())?;

      match *patch {
        Self::Moved { from, x, y } => painted
          .copy_from(&*image.view(from.x, from.y, from.width, from.height), x, y)
          .map_invalid_err()?,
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

  /// Requires everything it reads and paints to lie on a level `width` by `height` pixels.
  ///
  /// # Errors
  ///
  /// Returns an error naming the rectangle that does not.
  pub(crate) fn require_within(&self, width: u32, height: u32) -> XrfResult {
    let read: Option<Rect<u32>> = match *self {
      Self::Moved { from, .. } => Some(from),
      Self::Cleared { .. } => None,
    };

    for rect in [Some(self.get_target()), read].into_iter().flatten() {
      if !rect.is_within(width, height) {
        return Err(XrfError::invalid(format!(
          "{rect:?} does not lie on a level of {width}x{height} pixels"
        )));
      }
    }

    Ok(())
  }
}
