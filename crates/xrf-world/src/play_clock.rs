use std::time::{Duration, Instant};

use crate::host::world_host_pause::WorldHostPause;

/// Time a viewport's world plays by: the frames' clock without the host's pauses, as X-Ray's `Device.Pause` stops the
/// timers of weather, effects and sound while frames go on.
///
/// While paused it stays at the last frame before the pause, moving only as far as the pause's own time moves (a step).
/// After the pause it continues from there. It never runs ahead of the frames' clock, even when the host's steps do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlayClock {
  /// Delay behind the frames' clock.
  behind: Duration,
  /// Frames' clock at the last frame; `None` before the first.
  last: Option<Instant>,
  /// Pause at the last frame; `None` while playing.
  pause: Option<WorldHostPause>,
}

impl PlayClock {
  /// Advances to the frame at `now` under the host's `pause`, and returns the time the world plays at.
  pub(crate) fn advance(&mut self, now: Instant, pause: Option<WorldHostPause>) -> Instant {
    let passed: Duration = self
      .last
      .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));

    if let Some(pause) = pause {
      // A new pause holds the world at the last frame; a continuing one moves it by its own steps.
      let stepped: Duration = self
        .pause
        .map_or(Duration::ZERO, |last| pause.at.saturating_sub(last.at));

      self.behind = (self.behind + passed).saturating_sub(stepped);
    }

    self.last = Some(now);
    self.pause = pause;

    self.get_played(now)
  }

  /// Plays at the frames' clock from `now` on, forgetting every pause, as a sequence drawn at its own times needs.
  pub(crate) fn catch_up(&mut self, now: Instant) -> Instant {
    *self = Self {
      last: Some(now),
      ..Self::default()
    };

    now
  }

  /// Returns the time the world plays at for `now` on the frames' clock, as the last frame left it.
  pub(crate) fn get_played(&self, now: Instant) -> Instant {
    now.checked_sub(self.behind).unwrap_or(now)
  }
}
