use std::time::Duration;

/// Engine clock, `Device.dwTimeGlobal`: the level's clock accumulated frame by frame, each step at most `LONGEST_STEP`
/// and never negative.
///
/// Anything that steps or waits (particles, ambient effects and their wind, the camera's indoor estimate, campfires,
/// object lighting) reads this clock, so a jump of the level's clock, as at a sequence's start, is one ordinary step to
/// it. Functions of time (clouds, water, wind drift, object motions) read the level's clock, which a sequence sets
/// exactly.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct EngineClock {
  /// Level's clock at the last step; `None` before the first.
  last: Option<Duration>,
  now: Duration,
  /// Length of the last step, `Device.fTimeDelta`.
  step: Duration,
}

impl EngineClock {
  /// Longest step of a frame, the clamp of `fTimeDelta`.
  pub(crate) const LONGEST_STEP: Duration = Duration::from_millis(100);

  /// Steps to `level` on the level's clock and returns the engine's time; no time passes when the level's clock went
  /// back.
  pub(crate) fn advance(&mut self, level: Duration) -> Duration {
    self.step = self.last.map_or(Duration::ZERO, |last| {
      level.saturating_sub(last).min(Self::LONGEST_STEP)
    });
    self.now += self.step;
    self.last = Some(level);

    self.now
  }

  /// Returns the last step taken, zero before the second.
  pub(crate) fn get_step(&self) -> Duration {
    self.step
  }
}
