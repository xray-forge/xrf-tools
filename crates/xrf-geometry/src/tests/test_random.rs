use xrf_math::glam::Vec3;

/// A linear congruential generator, so a test's random sequence is the same every run.
pub(crate) struct TestRandom {
  seed: u64,
}

impl TestRandom {
  pub(crate) fn new(seed: u64) -> Self {
    Self { seed }
  }

  /// The next number in `[0, 1)`.
  pub(crate) fn next(&mut self) -> f32 {
    self.seed = self
      .seed
      .wrapping_mul(6_364_136_223_846_793_005)
      .wrapping_add(1_442_695_040_888_963_407);

    (self.seed >> 40) as f32 / (1u64 << 24) as f32
  }

  /// A point in the cube from the origin to `size` along each axis.
  pub(crate) fn point(&mut self, size: f32) -> Vec3 {
    Vec3::new(self.next(), self.next(), self.next()) * size
  }

  /// A unit direction, any way.
  pub(crate) fn direction(&mut self) -> Vec3 {
    Vec3::new(self.next() - 0.5, self.next() - 0.5, self.next() - 0.5).normalize_or(Vec3::Y)
  }
}
