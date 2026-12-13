use std::time::{Duration, Instant};

/// When a thread whose viewports draw nothing, their windows hidden, runs its next undrawn frame: one that advances the
/// world and takes each scene's posts, presenting nothing. Each is due an interval after the last frame began, the
/// frame rate's in force (the background limit's while in the background), whatever commands arrive meanwhile, so a
/// world streaming sound or loading keeps its cadence; and the thread looks again at least every `LOOK` for a window
/// shown again.
pub(crate) struct UndrawnPacer;

impl UndrawnPacer {
  /// The longest a thread waits before looking again at windows that may have been restored from minimised.
  pub(crate) const LOOK: Duration = Duration::from_millis(50);

  /// The interval undrawn frames keep without a limit: one each look at the windows.
  pub(crate) const UNLIMITED: Duration = Self::LOOK;

  /// How long to wait at `now` before the next look, the frame after `last_frame` due by the limit's `interval`, or
  /// none once it is due.
  pub(crate) fn get_wait(last_frame: Instant, interval: Option<Duration>, now: Instant) -> Option<Duration> {
    let due: Instant = last_frame + interval.unwrap_or(Self::UNLIMITED);
    let left: Duration = due.saturating_duration_since(now);

    (!left.is_zero()).then(|| left.min(Self::LOOK))
  }
}
