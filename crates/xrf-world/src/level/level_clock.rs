use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderViewportId;

use crate::level::level_clock_time::LevelClockTime;

/// A level's clock: how long it has played since the first frame the world gave it, resident or shown, less the pauses
/// it was driven through.
///
/// Each viewport plays behind the frames' clock by every pause of its own host, those before it showed the level too,
/// so the level takes only what its driver falls behind while driving it. It runs on alike as it is preloaded, shown,
/// handed to another viewport or left resident, and a pause before any of them is none of its own.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LevelClock {
  /// The first frame, on the frames' clock; none before it.
  opened: Option<Instant>,
  /// How far it stands behind the frames' clock: every pause it was driven through, less its steps.
  behind: Duration,
  /// The viewport that drove it at the last frame and how far behind the frames' clock that one played; none after a
  /// frame no viewport drove or a sequence's.
  driver: Option<(RenderViewportId, Duration)>,
}

impl LevelClock {
  /// Moves to the frame at `now`, driven by `viewport`, whose world plays at `played`.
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

  /// Moves to the frame at `now` while no viewport drives the level: it runs with the frames.
  pub(crate) fn play_undriven(&mut self, now: Instant) -> LevelClockTime {
    self.driver = None;

    self.get_time(now, self.behind)
  }

  /// Stands at a sequence's frame at `now`, whose times count from the level's first frame, every pause left aside
  /// until the sequence ends.
  pub(crate) fn play_sequence(&mut self, now: Instant) -> LevelClockTime {
    self.driver = None;

    self.get_time(now, Duration::ZERO)
  }

  /// The time at `now`, standing `behind` the frames' clock.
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
