use ddsfile::{D3DFormat, Dds, NewD3dParams};
use xrf_dds::{DdsFile, Rgba, RgbaImage};

use crate::scene::texture::decoded_texture::DecodedTexture;

/// A BC1 block of one colour in its three-colour mode, each row's left `solid` texels that colour and the rest cut.
fn create_block(colour: u16, solid: u32) -> [u8; 8] {
  let row: u8 = (0..4).fold(0, |row, texel| {
    row | ((if texel < solid { 0 } else { 3 }) << (texel * 2))
  });
  let [low, high] = colour.to_le_bytes();

  [low, high, low, high, row, row, row, row]
}

/// An 8x8 DXT1 file of two levels: the largest white down its left half and cut on its right, the second solid grey
/// throughout, as a compressor that averaged the cut texels' black into it ships it.
fn create_darkened_atlas() -> Vec<u8> {
  let mut dds: Dds = Dds::new_d3d(NewD3dParams {
    width: 8,
    height: 8,
    depth: None,
    format: D3DFormat::DXT1,
    mipmap_levels: Some(2),
    caps2: None,
  })
  .expect("a DXT1 file");
  let (white, grey): (u16, u16) = (0xffff, 0x8410);

  dds.data = [
    create_block(white, 4),
    create_block(white, 0),
    create_block(white, 4),
    create_block(white, 0),
    create_block(grey, 4),
  ]
  .concat();

  let mut bytes: Vec<u8> = Vec::new();

  dds.write(&mut bytes).expect("a written DDS");

  bytes
}

/// The rebuilt cut-out's levels decoded back to four channels, largest first.
fn rebuild() -> Vec<RgbaImage> {
  let rebuilt: DdsFile = DdsFile::read_from_bytes(
    &DecodedTexture::rebuild_cut_out(&create_darkened_atlas(), 0)
      .expect("a rebuilt cut-out")
      .expect("a texture that cuts"),
  )
  .expect("a rebuilt file that reads");

  (0..rebuilt.metadata().mipmap_levels.max(1))
    .map(|level| rebuilt.decode_rgba(level).expect("a level that decodes"))
    .collect()
}

/// Whether a texel is `expected` within the rounding of BC7's endpoints.
fn is_near(texel: &Rgba<u8>, expected: [u8; 4]) -> bool {
  texel
    .0
    .iter()
    .zip(expected)
    .all(|(got, expected)| got.abs_diff(expected) <= 2)
}

// The compressor's darkened second level takes its solid texels' white back, its coverage as shipped, and the largest
// level's cut texels take white too and stay white once stored, so no filtered edge reads black.
#[test]
fn rebuilds_a_cut_outs_colour_from_its_solid_texels() {
  let levels: Vec<RgbaImage> = rebuild();

  assert_eq!(levels.len(), 2);
  assert_eq!(levels[0].dimensions(), (8, 8));
  assert!(
    is_near(levels[0].get_pixel(0, 0), [255, 255, 255, 255]),
    "a solid texel keeps its own colour"
  );
  assert!(
    is_near(levels[0].get_pixel(7, 0), [255, 255, 255, 0]),
    "a cut texel takes its coarser level's colour: {:?}",
    levels[0].get_pixel(7, 0)
  );
  assert!(
    levels[1].pixels().all(|texel| is_near(texel, [255, 255, 255, 255])),
    "the second level's colour is its solid texels' alone, at its shipped coverage"
  );
}

// The rebuilt file is what the renderer uploads and its cache keeps: BC7, which keeps colour under a cut texel.
#[test]
fn stores_a_rebuilt_cut_out_as_bc7() {
  let bytes: Vec<u8> = DecodedTexture::rebuild_cut_out(&create_darkened_atlas(), 0)
    .expect("a rebuilt cut-out")
    .expect("a texture that cuts");
  let decoded: DecodedTexture = DecodedTexture::from_dds(&bytes).expect("a file the renderer reads");

  assert_eq!(
    (decoded.format, decoded.width, decoded.height, decoded.levels.len()),
    (wgpu::TextureFormat::Bc7RgbaUnorm, 8, 8, 2)
  );
}

// A texture an alpha-tested surface names that cuts no texel, as the darkened atlas does with its largest level dropped
// and its solid second level the largest kept, is left as shipped, so it keeps BC1's half a byte a texel.
#[test]
fn leaves_a_texture_that_cuts_nothing_as_shipped() {
  assert!(
    DecodedTexture::rebuild_cut_out(&create_darkened_atlas(), 1)
      .expect("a read texture")
      .is_none()
  );
}
