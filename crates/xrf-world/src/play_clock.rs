use std::time::{Duration, Instant};

use crate::host::world_host_pause::WorldHostPause;

/// The time a viewport's world plays by: the frames' clock with its host's pauses left out, as X-Ray's
/// `Device.Pause` stops the timers its weather, effects and sound run on while the frames go on.
///
/// While paused it stands where the last frame before the pause left it, moving only as far as the pause's own time
/// moves (a step); once the pause ends it goes on
/// with the frames from where it stood, behind them by every pause since. It never runs ahead of the frames' clock,
/// so a host's steps outrunning the frames only bring it up to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlayClock {
  /// How far it stands behind the frames' clock.
  behind: Duration,
  /// The frames' clock at the last frame, none before the first.
  last: Option<Instant>,
  /// The pause the last frame stood at, none while playing.
  pause: Option<WorldHostPause>,
}

impl PlayClock {
  /// Moves to the frame at `now` under `pause`, the host's pause this frame, and returns the time the world plays at.
  pub(crate) fn advance(&mut self, now: Instant, pause: Option<WorldHostPause>) -> Instant {
    let passed: Duration = self
      .last
      .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));

    if let Some(pause) = pause {
      // A pause just begun stands where the last frame left the world; one standing on moves by its own steps.
      let stepped: Duration = self
        .pause
        .map_or(Duration::ZERO, |last| pause.at.saturating_sub(last.at));

      self.behind = (self.behind + passed).saturating_sub(stepped);
    }

    self.last = Some(now);
    self.pause = pause;

    self.get_played(now)
  }

  /// Plays at the frames' clock from `now` on, as a sequence drawn at its own times does, forgetting every pause.
  pub(crate) fn catch_up(&mut self, now: Instant) -> Instant {
    *self = Self {
      last: Some(now),
      ..Self::default()
    };

    now
  }

  /// The time the world plays at when the frames' clock stands at `now`, as the last frame left it.
  pub(crate) fn get_played(&self, now: Instant) -> Instant {
    now.checked_sub(self.behind).unwrap_or(now)
  }
}
