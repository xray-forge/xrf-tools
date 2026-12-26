/// Random stream of xrAI's spawn build: MSVC's `rand` and VS2008's `std::random_shuffle`.
///
/// xrAI never seeds it, so it starts from the initial seed of 1, and the same draws in the same order give the shipped
/// result.
pub struct SpawnRandom {
  state: u32,
}

impl SpawnRandom {
  /// Number of bits in a `rand` result, as in `RAND_MAX`.
  const BITS: u32 = 15;
  const MAX: u64 = (1 << Self::BITS) - 1;

  /// Creates the stream with a thread's initial seed.
  pub fn new() -> Self {
    Self { state: 1 }
  }

  /// Returns the next `rand` value: bits 16 to 30 of `holdrand * 214013 + 2531011`.
  pub fn draw(&mut self) -> u32 {
    self.state = self.state.wrapping_mul(214_013).wrapping_add(2_531_011);

    (self.state >> 16) & Self::MAX as u32
  }

  /// Shuffles `items` (`_Random_shuffle`): swaps each element from the second on with one at a drawn index up to its
  /// own.
  ///
  /// A draw is widened by 15 bits at a time, up to 32, while its range is below the element's count.
  pub fn shuffle<T>(&mut self, items: &mut [T]) {
    for index in 2..=items.len() as u64 {
      let (mut range, mut value): (u64, u64) = (Self::MAX, u64::from(self.draw()));

      while range < index && range != u64::from(u32::MAX) {
        range = ((range << Self::BITS) | Self::MAX) & u64::from(u32::MAX);
        value = ((value << Self::BITS) | u64::from(self.draw())) & u64::from(u32::MAX);
      }

      items.swap(index as usize - 1, (value % index) as usize);
    }
  }
}

impl Default for SpawnRandom {
  fn default() -> Self {
    Self::new()
  }
}
