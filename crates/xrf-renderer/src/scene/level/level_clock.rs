use std::time::{Duration, Instant};

use crate::scene::level::level_time::LevelTime;

/// Clock of a level, started on the frame the world first played it (`RenderSceneFrame::opened`).
///
/// Each frame sets it to the time the world says the level has played (`RenderSceneFrame::level_time`), so the picture
/// pauses with the world's effects and sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LevelClock {
  started: Instant,
  now: Instant,
  played: Duration,
}

impl LevelClock {
  /// Creates a clock standing at `opened`.
  pub(crate) fn new(opened: Instant) -> Self {
    Self {
      started: opened,
      now: opened,
      played: Duration::ZERO,
    }
  }

  /// Moves the clock to a frame's time, counting the level as played since it opened. Ignores a frame before that.
  pub(crate) fn set_now(&mut self, now: Instant) {
    self.now = now;
    self.played = now.saturating_duration_since(self.started);
  }

  /// Sets how long the world says the level has played at this frame.
  pub(crate) fn set_played(&mut self, played: Duration) {
    self.played = played;
  }

  /// Returns the time the frame is drawn at.
  pub(crate) fn get_now(&self) -> Instant {
    self.now
  }

  /// Returns how long the level has played at this frame.
  pub(crate) fn get_time(&self) -> LevelTime {
    LevelTime::new(self.played)
  }

  /// Returns the frame clock's instant `time` after the level began, or `None` when the platform clock overflows.
  pub(crate) fn get_instant(&self, time: Duration) -> Option<Instant> {
    self.started.checked_add(time)
  }
}
