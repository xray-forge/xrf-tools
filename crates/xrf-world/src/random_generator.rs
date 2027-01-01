/// Random numbers in `[0, 1)`, as from `Random.randF`; the same seed gives the same sequence.
#[derive(Clone, Debug)]
pub(crate) struct RandomGenerator {
  state: u64,
}

impl RandomGenerator {
  pub(crate) fn new(seed: u64) -> Self {
    Self { state: seed.max(1) }
  }

  /// Returns the next number, the top 24 bits of `xorshift64*` as a fraction.
  pub(crate) fn next_fraction(&mut self) -> f32 {
    self.state ^= self.state >> 12;
    self.state ^= self.state << 25;
    self.state ^= self.state >> 27;

    (self.state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
  }

  /// Returns the next number between `min` and `max`, as `Random.randF(min, max)` does.
  pub(crate) fn between(&mut self, min: f32, max: f32) -> f32 {
    min + (max - min) * self.next_fraction()
  }
}
