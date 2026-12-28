use std::time::{Duration, Instant};

use crate::thread::retry_backoff::RetryBackoff;

/// Pause before the renderer starts again after losing its GPU.
///
/// A scene or a pass that hangs the GPU does so at every start, and Windows gives up on a driver that is reset too
/// often. The first loss has no pause, and each that follows soon doubles it.
#[derive(Debug, Default)]
pub(crate) struct LossBackoff {
  /// Time of the last loss with the pause after it.
  last: Option<(Instant, Duration)>,
}

impl LossBackoff {
  /// Time without a loss, past the pause, after which the next one counts as the first.
  pub(crate) const CALM: Duration = Duration::from_secs(60);

  /// Records a loss at `now` and returns the pause after it, if any.
  pub(crate) fn lose(&mut self, now: Instant) -> Option<Duration> {
    let pause: Option<Duration> = self
      .last
      .filter(|(at, pause)| now.duration_since(*at) < *pause + Self::CALM)
      .map(|(_, pause)| (pause * 2).clamp(RetryBackoff::FIRST, RetryBackoff::LONGEST));

    self.last = Some((now, pause.unwrap_or_default()));

    pause
  }
}
