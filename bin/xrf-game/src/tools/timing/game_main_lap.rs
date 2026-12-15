use std::time::{Duration, Instant};

use crate::tools::timing::game_main_part::GameMainPart;

/// Timer of one main thread iteration that reads the clock once per boundary, so each read ends one stretch and begins
/// the next. Parts, the wait and stretches timed only in the total cost one read each. The next iteration starts where
/// this one ended (`restart`) without a read of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameMainLap {
  /// Iteration start.
  began: Instant,
  /// Start of the current stretch, the last clock read.
  at: Instant,
  /// Time spent in the platform wait.
  waited: Duration,
  /// Time per part, by index.
  parts: [Duration; GameMainPart::ALL.len()],
}

impl GameMainLap {
  /// Creates an iteration started `at` with nothing timed.
  pub(crate) fn begin(at: Instant) -> Self {
    Self {
      began: at,
      at,
      waited: Duration::ZERO,
      parts: [Duration::ZERO; GameMainPart::ALL.len()],
    }
  }

  /// Ends the current stretch, counted only in the total, as the wait or a part begins.
  pub(crate) fn pass(&mut self) {
    self.take();
  }

  /// Ends the platform wait begun at the last read, excluding it from the iteration time.
  pub(crate) fn end_wait(&mut self) {
    self.waited = self.take();
  }

  /// Ends `part`, begun at the last read.
  pub(crate) fn end(&mut self, part: GameMainPart) {
    self.parts[part.get_index()] = self.take();
  }

  /// Returns the end of the last stretch, the iteration end once its last part ended.
  pub(crate) fn get_at(&self) -> Instant {
    self.at
  }

  /// Returns the iteration time from its start to the last read, excluding the wait.
  pub(crate) fn get_work(&self) -> Duration {
    self
      .at
      .saturating_duration_since(self.began)
      .saturating_sub(self.waited)
  }

  /// Returns part times in `GameMainPart::ALL` order; zero for a part not ended.
  pub(crate) fn get_parts(&self) -> &[Duration] {
    &self.parts
  }

  /// Starts the next iteration at the last read.
  pub(crate) fn restart(&mut self) {
    *self = Self::begin(self.at);
  }

  /// Reads the clock and returns the stretch since the last read, starting a new one.
  fn take(&mut self) -> Duration {
    let now: Instant = Instant::now();
    let took: Duration = now.saturating_duration_since(self.at);

    self.at = now;
    took
  }
}
