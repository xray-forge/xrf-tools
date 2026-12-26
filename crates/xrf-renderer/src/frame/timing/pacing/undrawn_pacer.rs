use std::time::{Duration, Instant};

/// Schedules the undrawn frames of a thread whose windows are all hidden, which advance the world and take each scene's
/// posts without presenting.
///
/// Each is due one interval of the current frame rate limit after the last frame began, whatever commands arrive, so
/// streaming and loading keep their pace. The thread also checks for restored windows at least every `LOOK`.
pub(crate) struct UndrawnPacer;

impl UndrawnPacer {
  /// Longest wait before checking whether a minimised window was restored.
  pub(crate) const LOOK: Duration = Duration::from_millis(50);

  /// Interval between undrawn frames without a frame rate limit.
  pub(crate) const UNLIMITED: Duration = Self::LOOK;

  /// Returns how long to wait at `now` before the next check, or `None` when the next undrawn frame is due.
  pub(crate) fn get_wait(last_frame: Instant, interval: Option<Duration>, now: Instant) -> Option<Duration> {
    let due: Instant = last_frame + interval.unwrap_or(Self::UNLIMITED);
    let left: Duration = due.saturating_duration_since(now);

    (!left.is_zero()).then(|| left.min(Self::LOOK))
  }
}
