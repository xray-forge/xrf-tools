/// Noise that is the same on every host and run, for generated data.
pub struct SyntheticNoise;

impl SyntheticNoise {
  /// Hashes two numbers into 32 bits that all vary with either.
  pub fn hash(first: u32, second: u32) -> u32 {
    first.wrapping_mul(0x9E37_79B1) ^ second.wrapping_mul(0x85EB_CA77)
  }
}
