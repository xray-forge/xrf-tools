use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderViewportId;

use crate::level::level_clock_time::LevelClockTime;

/// Play time of a level since its first frame, resident or shown, without the pauses it was driven through.
///
/// Each viewport is behind the frames' clock by all of its host's pauses, including those before it showed the level.
/// The level therefore adds only the delay its driver gains while driving it, and runs on unchanged when it is shown,
/// handed to another viewport or left resident.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LevelClock {
  /// First frame, on the frames' clock; `None` before it.
  opened: Option<Instant>,
  /// Delay behind the frames' clock: every pause the level was driven through, less the steps within it.
  behind: Duration,
  /// Viewport that drove the last frame, with its delay behind the frames' clock; `None` after an undriven frame or one
  /// of a sequence.
  driver: Option<(RenderViewportId, Duration)>,
}

impl LevelClock {
  /// Advances to the frame at `now`, driven by `viewport`, whose play time is `played`.
  pub(crate) fn play(&mut self, now: Instant, viewport: RenderViewportId, played: Instant) -> LevelClockTime {
    let behind: Duration = now.saturating_duration_since(played);

    if let Some((last_viewport, last_behind)) = self.driver
      && last_viewport == viewport
    {
      self.behind = (self.behind + behind).saturating_sub(last_behind);
    }

    self.driver = Some((viewport, behind));

    self.get_time(now, self.behind)
  }

  /// Advances to the frame at `now` without a driver, along with the frames.
  pub(crate) fn play_undriven(&mut self, now: Instant) -> LevelClockTime {
    self.driver = None;

    self.get_time(now, self.behind)
  }

  /// Returns the time of a sequence's frame at `now`, counted from the level's first frame with every pause ignored.
  pub(crate) fn play_sequence(&mut self, now: Instant) -> LevelClockTime {
    self.driver = None;

    self.get_time(now, Duration::ZERO)
  }

  /// Returns the level's time at `now` with a delay of `behind`.
  fn get_time(&mut self, now: Instant, behind: Duration) -> LevelClockTime {
    let opened: Instant = *self.opened.get_or_insert(now);
    let passed: Duration = now.saturating_duration_since(opened);
    let level: Duration = passed.saturating_sub(behind);

    LevelClockTime {
      opened,
      level,
      behind: passed - level,
    }
  }
}
