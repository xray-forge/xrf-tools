use ddsfile::{Caps2, D3DFormat, Dds, FourCC, NewD3dParams, PixelFormat, PixelFormatFlags};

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

/// A DXT1 file of a size, its whole chain zeros, with `caps2` saying what it is.
fn create_dxt1(size: (u32, u32), depth: Option<u32>, levels: u32, caps2: Option<Caps2>) -> Dds {
  Dds::new_d3d(NewD3dParams {
    width: size.0,
    height: size.1,
    depth,
    format: D3DFormat::DXT1,
    mipmap_levels: Some(levels),
    caps2,
  })
  .expect("a DXT1 file")
}

fn encode_dds(dds: &Dds) -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  dds.write(&mut bytes).expect("a written DDS");

  bytes
}

// A file whose chain stops before the levels its header names is drawn from the levels it holds.
#[test]
fn keeps_the_whole_levels_of_a_chain_cut_short_in_its_file() {
  let mut dds: Dds = create_dxt1((16, 16), None, 5, None);

  // 16x16 is 128 bytes of BC1 and 8x8 is 32: the file stops partway into the third level.
  dds.data.truncate(128 + 32 + 4);

  let decoded: DecodedTexture = DecodedTexture::from_dds(&encode_dds(&dds)).expect("a decoded texture");

  assert_eq!(decoded.levels.len(), 2);
  assert!(!decoded.is_expanded);
}

// A block texture's base must be whole blocks to upload as stored, so a smaller one is expanded to texels.
#[test]
fn expands_a_block_texture_whose_base_is_not_whole_blocks() {
  let decoded: DecodedTexture =
    DecodedTexture::from_dds(&encode_dds(&create_dxt1((6, 6), None, 1, None))).expect("a decoded texture");

  assert!(decoded.is_expanded);
  assert_eq!((decoded.width, decoded.height), (6, 6));
  assert_eq!(decoded.format, wgpu::TextureFormat::Rgba8Unorm);
}

#[test]
fn reads_a_cube_as_six_faces_and_a_volume_as_a_layer_a_slice() {
  let mut cube: Dds = create_dxt1((4, 4), None, 1, Some(Caps2::CUBEMAP | Caps2::CUBEMAP_ALLFACES));
  let mut volume: Dds = create_dxt1((4, 4), Some(3), 1, Some(Caps2::VOLUME));

  // One 4x4 block of BC1 is eight bytes: six of them a cube's faces, three a volume's slices.
  cube.data = vec![0; 6 * 8];
  volume.data = vec![0; 3 * 8];

  let cube: DecodedTexture = DecodedTexture::from_dds(&encode_dds(&cube)).expect("a decoded cube");
  let volume: DecodedTexture = DecodedTexture::from_dds(&encode_dds(&volume)).expect("a decoded volume");

  assert_eq!(cube.layers, DecodedTexture::CUBE_FACES);
  assert!(!cube.is_volume);
  assert_eq!(volume.layers, 3);
  assert!(volume.is_volume);
}

/// A cube of 2x2 faces and one level, its payload empty.
fn create_cube(format: D3DFormat) -> Dds {
  Dds::new_d3d(NewD3dParams {
    width: 2,
    height: 2,
    depth: None,
    format,
    mipmap_levels: Some(1),
    caps2: Some(Caps2::CUBEMAP | Caps2::CUBEMAP_ALLFACES),
  })
  .expect("a cube")
}

// A high dynamic range sky, as modded trees ship, is a cube of half floats, red first under either API's name.
#[test]
fn reads_a_half_float_cube_as_its_texels() {
  let mut cube: Dds = create_cube(D3DFormat::A16B16G16R16F);

  // Named by its FourCC, as real files are: `ddsfile` writes this format as 64-bit RGB, which nobody reads back.
  cube.header.spf = PixelFormat {
    flags: PixelFormatFlags::FOURCC,
    fourcc: Some(FourCC(FourCC::A16B16G16R16F)),
    ..PixelFormat::default()
  };
  // Four texels of eight bytes a face, each face's bytes its own number.
  cube.data = (0..6u8).flat_map(|face| [face; 32]).collect();

  let decoded: DecodedTexture = DecodedTexture::from_dds(&encode_dds(&cube)).expect("a decoded cube");

  assert_eq!(decoded.format, wgpu::TextureFormat::Rgba16Float);
  assert_eq!(decoded.layers, DecodedTexture::CUBE_FACES);
  assert!(!decoded.is_expanded);
  assert_eq!(decoded.levels, vec![cube.data]);
}

// No GPU format holds three bytes a texel, so a 24-bit sky (a modded tree's nights) is read with an opaque alpha added.
#[test]
fn widens_a_24_bit_cube_to_four_bytes_a_texel() {
  let mut cube: Dds = create_cube(D3DFormat::R8G8B8);

  // Four texels of blue, green, red a face, its blue the face's number.
  cube.data = (0..6u8).flat_map(|face| [face, 1, 2].repeat(4)).collect();

  let decoded: DecodedTexture = DecodedTexture::from_dds(&encode_dds(&cube)).expect("a decoded cube");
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

// Alpha and indices all set, so only the endpoints decide.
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

// The GPU makes no such texture: asked for one, it answers an error no slot hears of.
#[test]
fn refuses_a_cube_or_volume_no_texture_is_made_of() {
  let refuse = |size: (u32, u32), depth: Option<u32>, caps2: Caps2| {
    let mut dds: Dds = create_dxt1(size, depth, 1, Some(caps2));

    dds.data = vec![0; 8 * 64];

    DecodedTexture::from_dds(&encode_dds(&dds))
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default()
  };
  let cube: Caps2 = Caps2::CUBEMAP | Caps2::CUBEMAP_ALLFACES;

  assert!(refuse((8, 4), None, cube).contains("no square faces"));
  assert!(refuse((6, 6), None, cube).contains("not whole"));
  assert!(refuse((6, 4), Some(2), Caps2::VOLUME).contains("not whole"));
  assert_eq!(refuse((4, 4), None, cube), "", "a cube of whole blocks is read");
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

// Heights read back from the renderer's cache are the heights that were kept, and bytes holding anything but a whole
// chain at sides a derivation gives are refused, so they are integrated again.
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
