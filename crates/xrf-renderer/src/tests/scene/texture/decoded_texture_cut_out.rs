use ddsfile::{D3DFormat, Dds, NewD3dParams};

use crate::scene::texture::decoded_texture::DecodedTexture;

/// A BC1 block of one colour in its three-colour mode, each row's left `solid` texels that colour and the rest cut.
fn create_block(colour: u16, solid: u32) -> [u8; 8] {
  let row: u8 = (0..4).fold(0, |row, texel| row | ((if texel < solid { 0 } else { 3 }) << (texel * 2)));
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

// The compressor's darkened second level takes its solid texels' white back, its coverage as shipped, and the largest
// level's cut texels take white too, so no filtered edge reads black.
#[test]
fn rebuilds_a_cut_outs_colour_from_its_solid_texels() {
  let rebuilt: DecodedTexture = DecodedTexture::from_cut_out(&create_darkened_atlas(), 0).expect("a rebuilt cut-out");

  assert_eq!(rebuilt.format, wgpu::TextureFormat::Rgba8Unorm);
  assert_eq!((rebuilt.width, rebuilt.height, rebuilt.levels.len()), (8, 8, 2));

  let texel = |level: usize, index: usize| -> [u8; 4] { rebuilt.levels[level][index * 4..][..4].try_into().unwrap() };

  assert_eq!(texel(0, 0), [255, 255, 255, 255], "a solid texel keeps its own colour");
  assert_eq!(
    texel(0, 7),
    [255, 255, 255, 0],
    "a cut texel takes its coarser level's colour"
  );
  assert!(
    (0..16).all(|index| texel(1, index) == [255, 255, 255, 255]),
    "the second level's colour is its solid texels' alone, at its shipped coverage: {:?}",
    rebuilt.levels[1]
  );
}

// Dropped levels are rebuilt from the largest kept.
#[test]
fn rebuilds_a_cut_out_from_its_largest_kept_level() {
  let rebuilt: DecodedTexture = DecodedTexture::from_cut_out(&create_darkened_atlas(), 1).expect("a rebuilt cut-out");

  assert_eq!((rebuilt.width, rebuilt.height, rebuilt.levels.len()), (4, 4, 1));
  assert_eq!(
    &rebuilt.levels[0][..4],
    &[132, 130, 132, 255],
    "the grey as shipped, solid throughout"
  );
}

// A cut-out read back from the renderer's cache is the one kept, and bytes holding anything but whole levels at the
// sides it names are refused, so it is rebuilt again.
#[test]
fn reads_back_only_whole_cached_cut_outs() {
  let kept: DecodedTexture = DecodedTexture::from_cut_out(&create_darkened_atlas(), 0).expect("a rebuilt cut-out");
  let bytes: Vec<u8> = kept.to_cached_cut_out();
  let read: DecodedTexture = DecodedTexture::from_cached_cut_out(&bytes).expect("a whole cut-out");

  assert_eq!(
    (read.format, read.width, read.height),
    (wgpu::TextureFormat::Rgba8Unorm, 8, 8)
  );
  assert_eq!(read.levels, kept.levels);
  assert!(
    DecodedTexture::from_cached_cut_out(&bytes[..bytes.len() - 1]).is_none(),
    "a level cut short"
  );
  assert!(
    DecodedTexture::from_cached_cut_out(&[bytes.as_slice(), &[0]].concat()).is_none(),
    "bytes past it"
  );
  assert!(
    DecodedTexture::from_cached_cut_out(&[8, 0, 0, 0, 8, 0, 0, 0, 9, 0, 0, 0]).is_none(),
    "too many levels"
  );
  assert!(DecodedTexture::from_cached_cut_out(&[]).is_none());
}
