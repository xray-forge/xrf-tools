use xrf_game_overlay::OverlayImage;
use xrf_renderer_contract::RenderCapture;

use crate::save::game_save_thumbnail::GameSaveThumbnail;

/// A frame twice the thumbnail's width shrinks by two, each pixel the mean of its block, and decodes back as written.
#[test]
fn decodes_the_thumbnail_it_encodes() {
  let (width, height): (u32, u32) = (GameSaveThumbnail::WIDTH * 2, 4);
  let pixels: Vec<u8> = (0..width * height)
    .flat_map(|index: u32| {
      let (x, y): (u32, u32) = (index % width, index / width);

      [(x % 256) as u8, (y * 60) as u8, 200, 255]
    })
    .collect();
  let capture: RenderCapture = RenderCapture {
    width,
    height,
    pixels,
    frame: 0,
  };

  let png: Vec<u8> = GameSaveThumbnail::encode(&capture).expect("the thumbnail encodes");
  let thumbnail: OverlayImage = GameSaveThumbnail::decode(&png).expect("the thumbnail decodes");

  assert_eq!((thumbnail.width, thumbnail.height), (GameSaveThumbnail::WIDTH, 2));
  assert_eq!(thumbnail.rgba.len(), (GameSaveThumbnail::WIDTH * 2 * 4) as usize);
  // The first pixel averages x 0 and 1 of rows 0 and 1: red 0.5 rounds to 1, green 30.
  assert_eq!(&thumbnail.rgba[..4], &[1, 30, 200, 255]);
}

#[test]
fn refuses_what_is_not_a_png() {
  assert!(GameSaveThumbnail::decode(b"not a png").is_err());
}
