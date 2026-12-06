use std::time::{Duration, Instant};

use crate::scene::level::level_time::LevelTime;

/// A level's clock: begun once, at the frame on which the world first played the level (`RenderSceneFrame::opened`),
/// moved to each frame's time, then to how long the world says the level has played at it
/// (`RenderSceneFrame::level_time`), so its picture keeps the time the world's effects and sound run by and stands
/// still with them while their host pauses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LevelClock {
  started: Instant,
  now: Instant,
  played: Duration,
}

impl LevelClock {
  /// A clock begun at `opened`, standing there.
  pub(crate) fn new(opened: Instant) -> Self {
    Self {
      started: opened,
      now: opened,
      played: Duration::ZERO,
    }
  }

  /// Moves it to the time a frame is drawn at, the level played for as long as it lived; nothing for a frame before
  /// it began.
  pub(crate) fn set_now(&mut self, now: Instant) {
    self.now = now;
    self.played = now.saturating_duration_since(self.started);
  }

  /// Sets how long the level has played at this frame, as the world played it.
  pub(crate) fn set_played(&mut self, played: Duration) {
    self.played = played;
  }

  /// The time the frame is drawn at.
  pub(crate) fn get_now(&self) -> Instant {
    self.now
  }

  /// How long the level has played at this frame.
  pub(crate) fn get_time(&self) -> LevelTime {
    LevelTime::new(self.played)
  }

  /// The frames' clock instant `time` after the level began; none if the platform clock overflows.
  pub(crate) fn get_instant(&self, time: Duration) -> Option<Instant> {
    self.started.checked_add(time)
  }
}
