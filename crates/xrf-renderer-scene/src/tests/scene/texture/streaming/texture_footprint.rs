use xrf_math::glam::Vec2;

use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::texture_mip_chain::TextureMipChain;

const CHAIN: TextureMipChain = TextureMipChain {
  width: 2048,
  height: 1024,
  first_mip: 0,
  max_first_mip: 8,
};

// Trilinear filtering blends the mips on both sides of a footprint, so the finer one must be there.
#[test]
fn selects_the_finer_mip_of_the_two_a_footprint_blends() {
  let find = |texels: f32| TextureFootprint::find_mip(Vec2::new(texels / 2048.0, 8.0 / 1024.0), &CHAIN);

  assert_eq!([0.2, 1.0, 1.9, 2.0, 3.9, 4.1].map(find), [0, 0, 0, 1, 1, 2]);
}

#[test]
fn selects_by_the_axis_with_fewer_texels() {
  // Eight texels across and two down.
  assert_eq!(
    TextureFootprint::find_mip(Vec2::new(8.0 / 2048.0, 2.0 / 1024.0), &CHAIN),
    1
  );
}

// Anisotropic filtering takes at most sixteen samples, so a wider stretch is read coarser.
#[test]
fn a_stretch_past_the_filters_samples_counts_no_further() {
  // 128 texels across and one down, read as eight.
  assert_eq!(
    TextureFootprint::find_mip(Vec2::new(128.0 / 2048.0, 1.0 / 1024.0), &CHAIN),
    3
  );
}

#[test]
fn a_texture_no_view_shows_selects_the_coarsest_mip() {
  assert_eq!(TextureFootprint::find_mip(TextureFootprint::NONE.load, &CHAIN), 8);
  assert_eq!(TextureFootprint::NONE.scaled(0.0), TextureFootprint::NONE);
}
