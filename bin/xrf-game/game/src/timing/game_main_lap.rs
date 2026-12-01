use std::time::{Duration, Instant};

use crate::timing::game_main_part::GameMainPart;

/// One iteration of the main thread as it runs, timed by reading the clock once at each boundary between its stretches:
/// each read ends one stretch and begins the next, so the iteration's parts, its wait and the stretches timed only in
/// the whole (the settings applied before the wait, who holds input settled before the draw) cost a read each and
/// nothing is read twice. The next iteration begins where this one ended (`restart`), with no read of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameMainLap {
  /// When the iteration began.
  began: Instant,
  /// When the stretch running began: the clock's last read.
  at: Instant,
  /// How long the iteration rested in the platform's wait.
  waited: Duration,
  /// Each part's time, by its index.
  parts: [Duration; GameMainPart::ALL.len()],
}

impl GameMainLap {
  /// An iteration begun `at`, nothing timed yet.
  pub(crate) fn begin(at: Instant) -> Self {
    Self {
      began: at,
      at,
      waited: Duration::ZERO,
      parts: [Duration::ZERO; GameMainPart::ALL.len()],
    }
  }

  /// Ends the stretch running, timed in the whole alone, as the wait or a part begins.
  pub(crate) fn pass(&mut self) {
    self.take();
  }

  /// Ends the platform's wait, begun at the last read, so the iteration's time leaves it out.
  pub(crate) fn end_wait(&mut self) {
    self.waited = self.take();
  }

  /// Ends `part`, begun at the last read.
  pub(crate) fn end(&mut self, part: GameMainPart) {
    self.parts[part.get_index()] = self.take();
  }

  /// When the last stretch ended: the iteration's end once its last part ended.
  pub(crate) fn get_at(&self) -> Instant {
    self.at
  }

  /// What the iteration took from its beginning to its last read, the wait left out.
  pub(crate) fn get_work(&self) -> Duration {
    self
      .at
      .saturating_duration_since(self.began)
      .saturating_sub(self.waited)
  }

  /// Each part's time, in `GameMainPart::ALL`'s order; zero for a part not ended.
  pub(crate) fn get_parts(&self) -> &[Duration] {
    &self.parts
  }

  /// Begins the next iteration where this one's last read left it.
  pub(crate) fn restart(&mut self) {
    *self = Self::begin(self.at);
  }

  /// Reads the clock, answering the stretch since the last read, which the read now begins.
  fn take(&mut self) -> Duration {
    let now: Instant = Instant::now();
    let took: Duration = now.saturating_duration_since(self.at);

    self.at = now;
    took
  }
}
