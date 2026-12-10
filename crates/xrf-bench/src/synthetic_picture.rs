use xrf_testing::SyntheticNoise;

/// A square picture no encoder finds trivial: a gradient for each channel, each running its own way, under a byte of
/// hashed noise.
#[derive(Clone, Copy)]
pub struct SyntheticPicture {
  /// Texels a side.
  pub side: u32,
}

impl SyntheticPicture {
  /// The red, green, blue and alpha of the texel at `x`, `y`.
  pub fn get_texel(&self, x: u32, y: u32) -> [u8; 4] {
    let noise: u32 = SyntheticNoise::hash(x, y).wrapping_mul(0xC2B2_AE3D) >> 24;
    let gradient = |value: u32| ((value * 255 / (2 * self.side)) + (noise & 0x1F)) as u8;

    [
      gradient(x + y),
      gradient(x + self.side - y),
      gradient(2 * x),
      gradient(2 * y).wrapping_add(noise as u8 >> 2),
    ]
  }
}
