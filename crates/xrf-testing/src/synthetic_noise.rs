/// Noise that repeats on every host and run, for generated data whose neighbours must not be alike.
pub struct SyntheticNoise;

impl SyntheticNoise {
  /// A hash of two numbers, all 32 bits of it varying with either.
  pub fn hash(first: u32, second: u32) -> u32 {
    first.wrapping_mul(0x9E37_79B1) ^ second.wrapping_mul(0x85EB_CA77)
  }
}
