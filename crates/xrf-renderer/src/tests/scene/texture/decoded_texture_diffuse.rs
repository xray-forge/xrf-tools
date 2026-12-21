use ddsfile::{D3DFormat, Dds, NewD3dParams};
use xrf_dds::{DdsFile, Rgba, RgbaImage};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::diffuse_alpha::DiffuseAlpha;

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

/// A 16x16 file of one level, eight bits a channel, white with the alpha `alpha` gives each texel by its column and row.
fn create_white_texture(alpha: impl Fn(u32, u32) -> u8) -> Vec<u8> {
  let mut dds: Dds = Dds::new_d3d(NewD3dParams {
    width: 16,
    height: 16,
    depth: None,
    format: D3DFormat::A8B8G8R8,
    mipmap_levels: Some(1),
    caps2: None,
  })
  .expect("an eight-bit file");

  dds.data = (0..16 * 16)
    .flat_map(|index| [255, 255, 255, alpha(index % 16, index / 16)])
    .collect();

  let mut bytes: Vec<u8> = Vec::new();

  dds.write(&mut bytes).expect("a written DDS");

  bytes
}

/// The cut-out `bytes` rebuild to, its levels decoded back to four channels, largest first.
fn rebuild_levels(bytes: &[u8]) -> Vec<RgbaImage> {
  rebuild_levels_for(bytes, DiffuseAlpha::CutOut)
}

/// The diffuse `bytes` rebuild to for its `alpha`, as `rebuild_levels` decodes it.
fn rebuild_levels_for(bytes: &[u8], alpha: DiffuseAlpha) -> Vec<RgbaImage> {
  let rebuilt: DdsFile = DdsFile::read_from_bytes(
    &DecodedTexture::rebuild_diffuse(bytes, 0, alpha)
      .expect("a rebuilt diffuse")
      .expect("a texture that cuts"),
  )
  .expect("a rebuilt file that reads");

  (0..rebuilt.metadata().mipmap_levels.max(1))
    .map(|level| rebuilt.decode_rgba(level).expect("a level that decodes"))
    .collect()
}

/// The darkened atlas's rebuilt levels.
fn rebuild() -> Vec<RgbaImage> {
  rebuild_levels(&create_darkened_atlas())
}

/// A rebuilt texel's alpha, which BC7 keeps within a few steps.
fn get_alpha(level: &RgbaImage, column: u32, row: u32) -> u8 {
  level.get_pixel(column, row).0[3]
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
  let bytes: Vec<u8> = DecodedTexture::rebuild_diffuse(&create_darkened_atlas(), 0, DiffuseAlpha::CutOut)
    .expect("a rebuilt cut-out")
    .expect("a texture that cuts");
  let decoded: DecodedTexture = DecodedTexture::from_dds(&bytes).expect("a file the renderer reads");

  assert_eq!(
    (decoded.format, decoded.width, decoded.height, decoded.levels.len()),
    (wgpu::TextureFormat::Bc7RgbaUnorm, 8, 8, 2)
  );
}

// A one-bit edge stepping down a texel a row, cut on and above the diagonal, takes the straight line it steps along: a
// cut texel on the diagonal and the solid one below it ramp a third of a texel either side of half-way, near the 37 and
// 218 a line through the steps' midpoints gives, where the shipped alpha holds nought and full.
#[test]
fn smooths_a_one_bit_cut_outs_stepped_edge() {
  let levels: Vec<RgbaImage> = rebuild_levels(&create_white_texture(|column, row| if column < row { 255 } else { 0 }));

  for step in 4..12 {
    let (cut, solid): (u8, u8) = (get_alpha(&levels[0], step, step), get_alpha(&levels[0], step, step + 1));

    assert!(
      cut.abs_diff(32) <= 8,
      "a cut texel on the step ramps up to the line: {cut}"
    );
    assert!(
      solid.abs_diff(223) <= 8,
      "a solid texel below it ramps down to the line: {solid}"
    );
  }
}

// A blade a texel thin, which the smoothing alone would melt away, keeps its texels solid and its sides cut.
#[test]
fn keeps_a_one_texel_blade_whole() {
  let levels: Vec<RgbaImage> = rebuild_levels(&create_white_texture(|column, _| if column == 8 { 255 } else { 0 }));

  for row in 0..16 {
    assert!(get_alpha(&levels[0], 8, row) >= 250, "the blade's texel stays solid");
    assert!(
      get_alpha(&levels[0], 7, row) <= 5 && get_alpha(&levels[0], 9, row) <= 5,
      "its sides stay cut"
    );
  }
}

// An alpha graded between cut and solid is the artist's own edge, and is kept as drawn.
#[test]
fn keeps_a_graded_alpha_as_drawn() {
  let levels: Vec<RgbaImage> = rebuild_levels(&create_white_texture(|column, _| if column < 4 { 0 } else { 128 }));

  assert!(get_alpha(&levels[0], 10, 5).abs_diff(128) <= 2);
}

// A blended sprite takes its colour back as a cut-out does, but its alpha weighs it, so even a one-bit one stays put.
#[test]
fn rebuilds_a_blended_diffuses_colour_and_keeps_its_alpha() {
  let darkened: Vec<RgbaImage> = rebuild_levels_for(&create_darkened_atlas(), DiffuseAlpha::Blended);

  assert!(is_near(darkened[0].get_pixel(7, 0), [255, 255, 255, 0]));
  assert!(darkened[1].pixels().all(|texel| is_near(texel, [255, 255, 255, 255])));

  let stepped: Vec<RgbaImage> = rebuild_levels_for(
    &create_white_texture(|column, row| if column < row { 255 } else { 0 }),
    DiffuseAlpha::Blended,
  );

  for step in 4..12 {
    assert!(get_alpha(&stepped[0], step, step) <= 5, "a clear texel stays clear");
    assert!(
      get_alpha(&stepped[0], step, step + 1) >= 250,
      "a solid texel stays solid"
    );
  }
}

// A texture an alpha-tested surface names that cuts no texel, as the darkened atlas does with its largest level dropped
// and its solid second level the largest kept, is left as shipped, so it keeps BC1's half a byte a texel.
#[test]
fn leaves_a_texture_that_cuts_nothing_as_shipped() {
  assert!(
    DecodedTexture::rebuild_diffuse(&create_darkened_atlas(), 1, DiffuseAlpha::CutOut)
      .expect("a read texture")
      .is_none()
  );
}
