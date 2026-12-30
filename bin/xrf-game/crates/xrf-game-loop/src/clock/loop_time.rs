use std::time::Duration;

/// Tick being stepped and the simulated step length.
///
/// Systems read time only from here, never from the wall clock; game time belongs to the game state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopTime {
  /// Tick the step starts from; the step advances it.
  pub tick: u64,
  /// Simulated time per step.
  pub step: Duration,
}

impl LoopTime {
  /// Creates time at tick 0 with step `step`.
  pub fn new(step: Duration) -> Self {
    Self { tick: 0, step }
  }

  /// Returns the ticks that `span` lasts, rounded up, or 0 when a tick has no length.
  pub fn count_ticks(&self, span: Duration) -> u64 {
    match self.step.as_nanos() {
      0 => 0,
      step => u64::try_from(span.as_nanos().div_ceil(step)).unwrap_or(u64::MAX),
    }
  }

  /// Returns the time one step later.
  pub(crate) fn next(&self) -> Self {
    Self {
      tick: self.tick + 1,
      ..*self
    }
  }
}
