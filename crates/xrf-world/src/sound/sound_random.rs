use std::time::Duration;

use crate::random_generator::RandomGenerator;

/// Random numbers of the sound schedules, as `CRandom`, seeded so a driven run repeats the same sounds.
pub(crate) struct SoundRandom {
  random: RandomGenerator,
}

impl SoundRandom {
  pub(crate) fn new(seed: u64) -> Self {
    Self {
      random: RandomGenerator::new(seed),
    }
  }

  /// Returns an index below `count` (`Random.randI(count)`), or zero when `count` is zero.
  pub(crate) fn index(&mut self, count: usize) -> usize {
    if count == 0 {
      return 0;
    }

    ((self.random.next_fraction() * count as f32) as usize).min(count - 1)
  }

  /// Returns `Random.randI(least, most)` milliseconds, or `least` when the range is empty.
  pub(crate) fn millis(&mut self, [least, most]: [u32; 2]) -> Duration {
    let span: u32 = most.saturating_sub(least);

    Duration::from_millis(u64::from(least) + (span as f32 * self.random.next_fraction()) as u64)
  }

  /// Returns `Random.randF(least, most)`.
  pub(crate) fn between(&mut self, least: f32, most: f32) -> f32 {
    self.random.between(least, most)
  }

  /// Returns `Random.randF()`.
  pub(crate) fn fraction(&mut self) -> f32 {
    self.random.next_fraction()
  }
}
