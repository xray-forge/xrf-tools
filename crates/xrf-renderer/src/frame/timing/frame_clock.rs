use std::time::{Duration, Instant};

/// Clock that frames are drawn at: wall time, or a fixed step per frame.
///
/// A stepped clock advances equally at any frame rate, as a capture needs. If it runs ahead of the wall clock, it keeps
/// that lead after the step is cleared and never jumps back.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FrameClock {
  step: Option<Duration>,
  last: Option<Instant>,
  /// Lead of the last frame over the wall clock, kept by an unstepped clock.
  lead: Duration,
}

impl FrameClock {
  /// Sets the fixed time between frames from the next frame on; `None` follows the wall clock.
  pub(crate) fn set_step(&mut self, step: Option<Duration>) {
    self.step = step;
  }

  /// Returns the draw time of a frame begun at `wall`, never before the previous one.
  ///
  /// A stepped clock adds the step to the previous time, or holds it on overflow; an unstepped one adds the kept lead
  /// to `wall`.
  pub(crate) fn tick(&mut self, wall: Instant) -> Instant {
    let now: Instant = match (self.last, self.step) {
      (Some(last), Some(step)) => last.checked_add(step).unwrap_or(last),
      _ => wall.checked_add(self.lead).unwrap_or(wall),
    };
    let now: Instant = self.last.map_or(now, |last| now.max(last));

    self.lead = now.saturating_duration_since(wall);
    self.last = Some(now);

    now
  }
}
