use std::f32::consts::TAU;

use xrf_dds::D3DFormat;
use xrf_dds::fixtures::DdsFileFixture;
use xrf_material::NormalMapPacking;

use crate::scene::texture::decoded_texture::DecodedTexture;

// A header may claim any number of levels; only as many as halve the larger side down to one texel are read.
#[test]
fn counts_the_levels_a_size_can_hold() {
  assert_eq!(DecodedTexture::get_chain_length(1, 1), 1);
  assert_eq!(DecodedTexture::get_chain_length(0, 0), 1);
  assert_eq!(DecodedTexture::get_chain_length(256, 64), 9);
  assert_eq!(DecodedTexture::get_chain_length(5, 3), 3);
  assert_eq!(DecodedTexture::get_chain_length(u32::MAX, 1), 32);
}

// A shader reads a volume's slices as an array, a cube's faces as a cube, and anything else flat.
#[test]
fn reads_a_volume_as_an_array_and_a_cube_as_a_cube() {
  let texture = |layers: u32, is_volume: bool| DecodedTexture {
    format: wgpu::TextureFormat::Rgba8Unorm,
    width: 1,
    height: 1,
    layers,
    is_volume,
    levels: vec![vec![0; 4 * layers as usize]],
    layout: String::from("test"),
    is_expanded: false,
  };

  assert_eq!(texture(1, false).get_view_dimension(), wgpu::TextureViewDimension::D2);
  assert_eq!(
    texture(DecodedTexture::CUBE_FACES, false).get_view_dimension(),
    wgpu::TextureViewDimension::Cube
  );
  assert_eq!(
    texture(6, true).get_view_dimension(),
    wgpu::TextureViewDimension::D2Array
  );
  assert_eq!(
    texture(16, true).get_view_dimension(),
    wgpu::TextureViewDimension::D2Array
  );
}

fn create_dxt1(width: u32, height: u32) -> DdsFileFixture {
  DdsFileFixture::new(D3DFormat::DXT1, width, height)
}

// A file with fewer levels than its header claims is drawn from those it holds.
#[test]
fn keeps_the_whole_levels_of_a_chain_cut_short_in_its_file() {
  // 16x16 is 128 bytes of BC1 and 8x8 is 32: the file stops partway into the third level.
  let bytes: Vec<u8> = create_dxt1(16, 16).with_levels(5).to_bytes(vec![0; 128 + 32 + 4]);
  let decoded: DecodedTexture = DecodedTexture::from_dds(&bytes).expect("a decoded texture");

  assert_eq!(decoded.levels.len(), 2);
  assert!(!decoded.is_expanded);
}

// A block texture's base must be whole blocks to upload as stored, so a smaller one is expanded.
#[test]
fn expands_a_block_texture_whose_base_is_not_whole_blocks() {
  let decoded: DecodedTexture =
    DecodedTexture::from_dds(&create_dxt1(6, 6).to_bytes(vec![0; 4 * 8])).expect("a decoded texture");

  assert!(decoded.is_expanded);
  assert_eq!((decoded.width, decoded.height), (6, 6));
  assert_eq!(decoded.format, wgpu::TextureFormat::Rgba8Unorm);
}

#[test]
fn reads_a_cube_as_six_faces_and_a_volume_as_a_layer_a_slice() {
  // One 4x4 block of BC1 is eight bytes: six for a cube's faces, three for a volume's slices.
  let cube: Vec<u8> = create_dxt1(4, 4).with_cube_faces().to_bytes(vec![0; 6 * 8]);
  let volume: Vec<u8> = create_dxt1(4, 4).with_depth(3).to_bytes(vec![0; 3 * 8]);
  let cube: DecodedTexture = DecodedTexture::from_dds(&cube).expect("a decoded cube");
  let volume: DecodedTexture = DecodedTexture::from_dds(&volume).expect("a decoded volume");

  assert_eq!(cube.layers, DecodedTexture::CUBE_FACES);
  assert!(!cube.is_volume);
  assert_eq!(volume.layers, 3);
  assert!(volume.is_volume);
}

// High dynamic range skies of modded trees are cubes of half floats, red first under either API's name.
#[test]
fn reads_a_half_float_cube_as_its_texels() {
  // Four texels of eight bytes a face, each byte the face's number.
  let faces: Vec<u8> = (0..6u8).flat_map(|face| [face; 32]).collect();
  let cube: Vec<u8> = DdsFileFixture::new(D3DFormat::A16B16G16R16F, 2, 2)
    .with_cube_faces()
    .to_bytes(faces.clone());
  let decoded: DecodedTexture = DecodedTexture::from_dds(&cube).expect("a decoded cube");

  assert_eq!(decoded.format, wgpu::TextureFormat::Rgba16Float);
  assert_eq!(decoded.layers, DecodedTexture::CUBE_FACES);
  assert!(!decoded.is_expanded);
  assert_eq!(decoded.levels, vec![faces]);
}

// No GPU format has three bytes a texel, so a 24-bit sky, as in a modded tree's nights, gains an opaque alpha.
#[test]
fn widens_a_24_bit_cube_to_four_bytes_a_texel() {
  // Four texels of blue, green, red a face, with the face's number in blue.
  let faces: Vec<u8> = (0..6u8).flat_map(|face| [face, 1, 2].repeat(4)).collect();
  let cube: Vec<u8> = DdsFileFixture::new(D3DFormat::R8G8B8, 2, 2)
    .with_cube_faces()
    .to_bytes(faces);
  let decoded: DecodedTexture = DecodedTexture::from_dds(&cube).expect("a decoded cube");
  let widened: Vec<u8> = (0..6u8).flat_map(|face| [face, 1, 2, u8::MAX].repeat(4)).collect();

  assert_eq!(decoded.format, wgpu::TextureFormat::Bgra8Unorm);
  assert_eq!(decoded.layers, DecodedTexture::CUBE_FACES);
  assert_eq!(decoded.levels, vec![widened]);
}

fn create_flat(format: wgpu::TextureFormat, bytes: Vec<u8>) -> DecodedTexture {
  DecodedTexture {
    format,
    width: 4,
    height: 4,
    layers: 1,
    is_volume: false,
    levels: vec![bytes],
    layout: String::from("test"),
    is_expanded: false,
  }
}

// Alpha and indices are all set, so only the endpoints decide.
fn create_bc3_block(first: u16, second: u16) -> Vec<u8> {
  [
    [0xff; 8].as_slice(),
    &first.to_le_bytes(),
    &second.to_le_bytes(),
    &[0xff; 4],
  ]
  .concat()
}

#[test]
fn finds_blue_by_a_blocks_endpoints_or_a_texels_channel() {
  let (red, green, blue): (u16, u16, u16) = (0xf800, 0x07e0, 0x0001);
  let bc3 = |blocks: Vec<Vec<u8>>| create_flat(wgpu::TextureFormat::Bc3RgbaUnorm, blocks.concat());

  assert!(!bc3(vec![create_bc3_block(red, green), create_bc3_block(green | red, 0)]).has_blue());
  assert!(bc3(vec![create_bc3_block(red, green), create_bc3_block(red, blue)]).has_blue());
  assert!(bc3(vec![create_bc3_block(blue | red, green)]).has_blue());

  let bc1 = |first: u16| {
    create_flat(
      wgpu::TextureFormat::Bc1RgbaUnorm,
      [first.to_le_bytes().as_slice(), &red.to_le_bytes(), &[0xff; 4]].concat(),
    )
  };

  assert!(!bc1(green).has_blue());
  assert!(bc1(blue).has_blue());

  let opaque_red: Vec<u8> = [255, 0, 0, 255].repeat(16);

  assert!(!create_flat(wgpu::TextureFormat::Rgba8Unorm, opaque_red.clone()).has_blue());
  assert!(create_flat(wgpu::TextureFormat::Bgra8Unorm, opaque_red).has_blue());
  assert!(create_flat(wgpu::TextureFormat::R8Unorm, vec![0; 16]).has_blue());
}

// The GPU refuses such a texture with an error that no slot sees.
#[test]
fn refuses_a_cube_or_volume_no_texture_is_made_of() {
  let refuse = |file: DdsFileFixture| {
    DecodedTexture::from_dds(&file.to_bytes(vec![0; 8 * 64]))
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default()
  };

  assert!(refuse(create_dxt1(8, 4).with_cube_faces()).contains("no square faces"));
  assert!(refuse(create_dxt1(6, 6).with_cube_faces()).contains("not whole"));
  assert!(refuse(create_dxt1(6, 4).with_depth(2)).contains("not whole"));
  assert_eq!(
    refuse(create_dxt1(4, 4).with_cube_faces()),
    "",
    "a cube of whole blocks is read"
  );
}

#[test]
fn holds_a_texture_to_the_layers_a_device_makes() {
  let limits: wgpu::Limits = wgpu::Limits::default();
  let mut texture: DecodedTexture = create_flat(wgpu::TextureFormat::Rgba8Unorm, vec![0; 4]);

  texture.layers = limits.max_texture_array_layers;
  assert!(texture.is_within(&limits));

  texture.layers += 1;
  assert!(
    !texture.is_within(&limits),
    "a sequence of more frames than the device's layers"
  );
}

// Cached bytes that are not a whole chain of valid sides are refused, so the heights are integrated again.
#[test]
fn reads_back_only_whole_cached_heights() {
  let kept: DecodedTexture = DecodedTexture::from_heights(4, 2, vec![0.0, 0.25, 0.5, 1.0, 1.0, 0.5, 0.25, 0.0]);
  let bytes: Vec<u8> = kept.to_cached_height();
  let read: DecodedTexture = DecodedTexture::from_cached_height(&bytes).expect("whole heights");

  assert_eq!(
    (read.format, read.width, read.height),
    (wgpu::TextureFormat::R8Unorm, 4, 2)
  );
  assert_eq!(read.levels, kept.levels);

  assert!(
    DecodedTexture::from_cached_height(&bytes[..bytes.len() - 1]).is_none(),
    "a chain cut short"
  );
  assert!(
    DecodedTexture::from_cached_height(&[bytes.as_slice(), &[0]].concat()).is_none(),
    "bytes past it"
  );
  assert!(DecodedTexture::from_cached_height(&[3, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).is_none());
  assert!(DecodedTexture::from_cached_height(&[]).is_none());
}

// A texel's bytes are blue, green, red and alpha. Grooves across the texture read alike with Y up or down, so only the
// packing tells their ridges from their hollows.
#[test]
fn integrates_the_same_heights_from_either_packing_of_a_normal_map() {
  const SIZE: u32 = 128;

  let integrate = |packing: NormalMapPacking, pack: fn([u8; 3]) -> [u8; 4]| -> DecodedTexture {
    let texels: Vec<u8> = (0..SIZE * SIZE)
      .flat_map(|index| {
        let y: f32 = 0.6 * (TAU * 10.0 * (index / SIZE) as f32 / SIZE as f32).cos();
        let normal: [f32; 3] = [0.0, y, (1.0 - y * y).sqrt()];

        pack(normal.map(|it| ((it * 0.5 + 0.5) * 255.0).round() as u8))
      })
      .collect();

    DecodedTexture::from_normal_map(
      &DdsFileFixture::new(D3DFormat::A8R8G8B8, SIZE, SIZE).to_bytes(texels),
      packing,
    )
    .unwrap()
  };
  let ordinary: DecodedTexture = integrate(NormalMapPacking::Xy, |[x, y, _]| [0, 255 - y, x, 255]);
  let with_gloss: DecodedTexture = integrate(NormalMapPacking::GlossZyx, |[x, y, z]| [y, z, 77, x]);
  let heights = || ordinary.levels[0].iter().zip(&with_gloss.levels[0]);

  assert!(ordinary.levels[0].iter().any(|it| *it < 50), "the relief is kept");
  assert!(heights().all(|(one, other)| one.abs_diff(*other) <= 2));
}
