use std::time::{Duration, Instant};

use crate::scene::level::level_time::LevelTime;

/// A level's clock on the frames' clock: begun once, at the frame on which the world first played the level
/// (`RenderSceneFrame::opened`), so its picture keeps the time the world's effects and sound run by; moved to each
/// frame's time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LevelClock {
  started: Instant,
  now: Instant,
}

impl LevelClock {
  /// A clock begun at `opened`, standing there.
  pub(crate) fn new(opened: Instant) -> Self {
    Self {
      started: opened,
      now: opened,
    }
  }

  /// Moves it to the time a frame is drawn at.
  pub(crate) fn set_now(&mut self, now: Instant) {
    self.now = now;
  }

  /// The time the frame is drawn at.
  pub(crate) fn get_now(&self) -> Instant {
    self.now
  }

  /// How long the level has lived at this frame; nothing for a frame before it began.
  pub(crate) fn get_time(&self) -> LevelTime {
    LevelTime::new(self.now.saturating_duration_since(self.started))
  }

  /// The frames' clock instant `time` after the level began; none if the platform clock overflows.
  pub(crate) fn get_instant(&self, time: Duration) -> Option<Instant> {
    self.started.checked_add(time)
  }
}
