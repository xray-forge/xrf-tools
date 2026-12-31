use xrf_image::{Rgba, RgbaImage};
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

use crate::picture::{LevelMapDdsSettings, LevelMapFormat, LevelMapPicture};
use crate::request::LevelMapPlan;

const DDS: LevelMapFormat = LevelMapFormat::Dds(LevelMapDdsSettings {
  format: TextureEncodingFormat::Bc7,
  quality: TextureEncodingQuality::Fast,
  is_mipmapped: true,
});

#[test]
fn resizes_to_at_most_the_map_keeping_its_shape() {
  let png: LevelMapFormat = LevelMapFormat::Png;

  assert_eq!(LevelMapPicture::get_size((4096, 2732), png, 2048), (2048, 1366));
  assert_eq!(LevelMapPicture::get_size((4096, 2732), png, 8192), (4096, 2732));
  assert_eq!(LevelMapPicture::get_size((1000, 3000), png, 1500), (500, 1500));
}

#[test]
fn rounds_a_dds_to_whole_blocks() {
  // 2732 / 2 is 1366, between the blocks 1364 and 1368, nearer the second.
  assert_eq!(LevelMapPicture::get_size((4096, 2732), DDS, 2048), (2048, 1368));
  assert_eq!(LevelMapPicture::get_size((5, 3), DDS, 5), (4, 4));
}

#[test]
fn plans_the_size_and_scale_of_a_file() {
  let plan: LevelMapPlan = LevelMapPlan {
    width: 257,
    height: 130,
    metres_per_pixel: 2.0,
    tiles: 1,
    supersampling: 2,
  };
  let file: LevelMapPlan = plan.with_format(DDS);

  assert_eq!(plan.with_format(LevelMapFormat::Png), plan);
  assert_eq!((file.width, file.height), (256, 132));
  assert_eq!(file.metres_per_pixel, 514.0 / 256.0);
}

#[test]
fn lays_a_map_over_its_backdrop_opaque() {
  let mut map: RgbaImage = RgbaImage::from_pixel(2, 1, Rgba([200, 100, 0, 255]));

  map.put_pixel(1, 0, Rgba([200, 100, 0, 0]));
  LevelMapPicture::flatten_onto(&mut map, [10, 20, 30]);

  assert_eq!(map.get_pixel(0, 0).0, [200, 100, 0, 255]);
  assert_eq!(map.get_pixel(1, 0).0, [10, 20, 30, 255]);
}
