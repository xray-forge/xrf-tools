use std::time::Duration;

/// Loop time of the tick being stepped: the tick and the simulated step length. Systems read time only from it, never
/// the wall clock; game time belongs to the game state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopTime {
  /// Tick being stepped from; the step advances it.
  pub tick: u64,
  /// Simulated time per step.
  pub step: Duration,
}

impl LoopTime {
  /// Creates time at tick 0 with step `step`.
  pub fn new(step: Duration) -> Self {
    Self { tick: 0, step }
  }

  /// Returns the time one step later.
  pub(crate) fn next(&self) -> Self {
    Self {
      tick: self.tick + 1,
      ..*self
    }
  }
}
