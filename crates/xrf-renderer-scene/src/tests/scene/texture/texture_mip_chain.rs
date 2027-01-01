use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::texture_mip_chain::TextureMipChain;

fn create_texture(width: u32, height: u32) -> DecodedTexture {
  let levels: Vec<Vec<u8>> = (0..)
    .map(|level: u32| (width >> level, height >> level))
    .take_while(|&(width, height)| width >= 4 && height >= 4)
    .map(|(width, height)| vec![0; (width * height) as usize])
    .collect();

  DecodedTexture {
    format: wgpu::TextureFormat::Bc3RgbaUnorm,
    width,
    height,
    layers: 1,
    is_volume: false,
    levels,
    layout: String::from("DXT5"),
    is_expanded: false,
  }
}

#[test]
fn a_size_limit_drops_the_mips_above_it_by_the_longer_side() {
  let mut cut: DecodedTexture = create_texture(256, 128);
  let chain: TextureMipChain = cut.limit_size(64);

  assert_eq!((cut.width, cut.height, cut.levels.len()), (64, 32, 4));
  assert_eq!(cut.levels[0].len(), 64 * 32);
  assert_eq!(
    chain,
    TextureMipChain {
      width: 256,
      height: 128,
      first_mip: 2,
      max_first_mip: 5,
    },
    "it still tells the file's size"
  );
}

#[test]
fn a_texture_within_the_limit_keeps_every_mip() {
  let mut whole: DecodedTexture = create_texture(256, 128);
  let chain: TextureMipChain = whole.limit_size(256);

  assert_eq!((whole.width, whole.levels.len(), chain.first_mip), (256, 6, 0));
}

#[test]
fn a_block_texture_stays_whole_blocks_and_keeps_its_last_mip() {
  let cut = |width: u32, height: u32| {
    let mut texture: DecodedTexture = create_texture(width, height);

    texture.limit_size(1);

    texture
  };
  let small: DecodedTexture = cut(8, 8);

  assert_eq!((small.width, small.height, small.levels.len()), (4, 4, 1));

  let single: DecodedTexture = cut(4, 4);

  assert_eq!((single.width, single.levels.len()), (4, 1));

  // Half of twelve is no whole block.
  let uneven: DecodedTexture = cut(12, 12);

  assert_eq!(uneven.width, 12);
}

#[test]
fn finds_a_mip_by_the_size_it_returns_for_it() {
  let chain: TextureMipChain = TextureMipChain::of(&create_texture(1024, 512));

  for mip in 0..=chain.max_first_mip {
    assert_eq!(chain.find_mip(chain.get_size(mip)), mip);
  }
}
