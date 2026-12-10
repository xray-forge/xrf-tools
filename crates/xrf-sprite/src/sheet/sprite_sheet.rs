use image::RgbaImage;
use xrf_dds::DdsEncoding;
use xrf_error::{XrfError, XrfResult};

use crate::sheet::SpriteRect;

/// The canvas sprites are packed into.
pub(crate) struct SpriteSheet;

impl SpriteSheet {
  /// The most pixels a sheet may have along one side.
  const MAX_SIDE: u32 = 32 * 1024;

  /// A transparent canvas holding every one of `rects`.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::measure`] does.
  pub(crate) fn create(rects: impl IntoIterator<Item = SpriteRect>) -> XrfResult<RgbaImage> {
    let (width, height) = Self::measure(rects)?;

    Ok(RgbaImage::new(width, height))
  }

  /// The width and height of the smallest sheet of whole [`DdsEncoding::BLOCK_SIZE`] blocks that holds every one of
  /// `rects`: rounding adds at most three pixels a side, and none to a side already whole.
  ///
  /// # Errors
  ///
  /// Returns an error when there is nothing to hold, or when a side passes 32K pixels.
  pub(crate) fn measure(rects: impl IntoIterator<Item = SpriteRect>) -> XrfResult<(u32, u32)> {
    let (width, height): (u32, u32) = rects.into_iter().fold((0, 0), |(width, height), rect| {
      (width.max(rect.get_right()), height.max(rect.get_bottom()))
    });

    if width == 0 || height == 0 {
      return Err(XrfError::invalid(
        "No sprite is laid out on the sheet, so there is none to pack",
      ));
    }

    if width > Self::MAX_SIDE || height > Self::MAX_SIDE {
      return Err(XrfError::invalid(format!(
        "A sheet of {width}x{height} pixels is too large, the most is {0}x{0}",
        Self::MAX_SIDE
      )));
    }

    Ok((
      width.next_multiple_of(DdsEncoding::BLOCK_SIZE),
      height.next_multiple_of(DdsEncoding::BLOCK_SIZE),
    ))
  }
}

#[cfg(test)]
mod tests {
  use image::RgbaImage;
  use xrf_error::XrfResult;

  use super::SpriteSheet;
  use crate::sheet::SpriteRect;

  /// The size of the sheet holding sprites of `(x, y, w, h)` pixels.
  fn measure(rects: &[(u32, u32, u32, u32)]) -> XrfResult<(u32, u32)> {
    SpriteSheet::measure(rects.iter().map(|&(x, y, w, h)| SpriteRect { x, y, w, h }))
  }

  #[test]
  fn bounds_the_furthest_sprite_edges() {
    // The furthest edges are 1023x1020, of which only the width needs rounding.
    assert_eq!(
      measure(&[(0, 0, 90, 44), (933, 910, 90, 110), (180, 88, 90, 44)]).expect("a sheet"),
      (1024, 1020)
    );
  }

  #[test]
  fn rounds_a_side_up_to_whole_blocks_and_leaves_a_whole_one_alone() {
    for (content, expected) in [
      ((1023, 1020), (1024, 1020)),
      ((1019, 1019), (1020, 1020)),
      ((38, 22), (40, 24)),
      ((50, 50), (52, 52)),
      ((2900, 1000), (2900, 1000)),
      ((980, 1012), (980, 1012)),
    ] {
      assert_eq!(measure(&[(0, 0, content.0, content.1)]).expect("a sheet"), expected);
    }
  }

  #[test]
  fn refuses_a_side_past_the_largest_sheet() {
    assert_eq!(measure(&[(32_764, 0, 4, 4)]).expect("the widest sheet"), (32 * 1024, 4));

    for rect in [
      (32_768, 0, 1, 1),
      (0, 32_768, 1, 1),
      // Past `u32`, where wrapping would bring it back inside.
      (u32::MAX - 2, 0, 10, 10),
      (0, u32::MAX, 1, 1),
    ] {
      assert!(measure(&[rect]).is_err(), "{rect:?} must be refused");
    }
  }

  #[test]
  fn refuses_a_sheet_of_nothing() {
    assert!(measure(&[]).is_err());
  }

  #[test]
  fn creates_a_transparent_canvas_of_that_size() {
    let canvas: RgbaImage = SpriteSheet::create([SpriteRect { x: 4, y: 0, w: 5, h: 3 }]).expect("a canvas");

    assert_eq!(canvas.dimensions(), (12, 4));
    assert!(canvas.as_raw().iter().all(|&channel| channel == 0));
  }
}
