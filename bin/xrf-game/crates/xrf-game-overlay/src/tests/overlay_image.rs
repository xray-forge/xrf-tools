//! An image's own pixels: cut out of and reduced, whatever it shows.

use xrf_math::Rect;

use crate::part::overlay_image::OverlayImage;

/// An image of one row holding `pixels`.
fn row(pixels: &[[u8; 4]]) -> OverlayImage {
  OverlayImage {
    width: pixels.len() as u32,
    height: 1,
    rgba: pixels.concat(),
  }
}

#[test]
fn cuts_the_pixels_of_a_rectangle_and_none_running_off_the_image() {
  // Each pixel's red is its column and its green its row.
  let image: OverlayImage = OverlayImage {
    width: 8,
    height: 4,
    rgba: (0..4u8)
      .flat_map(|y| (0..8u8).flat_map(move |x| [x, y, 0, 255]))
      .collect(),
  };
  let cut: OverlayImage = image.crop(&Rect::new(2, 2, 4, 2)).unwrap();

  assert_eq!((cut.width, cut.height), (4, 2));
  assert_eq!(&cut.rgba[..4], [2, 2, 0, 255]);
  assert_eq!(&cut.rgba[cut.rgba.len() - 4..], [5, 3, 0, 255]);
  assert_eq!(image.crop(&Rect::new(6, 2, 4, 2)), None);
}

#[test]
fn averages_the_pixels_each_reduced_one_stands_for() {
  let image: OverlayImage = row(&[[0, 0, 0, 255], [90, 0, 0, 255], [180, 0, 0, 255]]);

  // Three into two: each takes a whole pixel and half of the middle one.
  assert_eq!(image.into_reduced(2, 1), row(&[[30, 0, 0, 255], [150, 0, 0, 255]]));
}

#[test]
fn lends_no_colour_of_what_is_transparent() {
  let image: OverlayImage = row(&[[200, 100, 0, 255], [0, 0, 255, 0]]);

  assert_eq!(image.into_reduced(1, 1), row(&[[200, 100, 0, 128]]));
}

#[test]
fn never_enlarges() {
  let image: OverlayImage = row(&[[1, 2, 3, 255], [4, 5, 6, 255]]);

  assert_eq!(image.clone().into_reduced(50, 50), image);
}
