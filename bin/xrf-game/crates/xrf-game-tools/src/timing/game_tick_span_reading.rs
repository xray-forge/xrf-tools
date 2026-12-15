use std::time::Duration;

use serde::Serialize;
use xrf_game_loop::LoopTiming;

/// Timed span of a loop tick, main thread iteration or overlay build as agents read it, in microseconds:
/// latest, and mean and worst over the last second, each null when unknown.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameTickSpanReading {
  /// Span name as the readouts show it.
  pub(crate) name: &'static str,
  /// Latest time; null before the first tick.
  pub(crate) last_us: Option<f64>,
  /// Mean over the last second of ticks; null before one ran.
  pub(crate) mean_us: Option<f64>,
  /// Worst over the last second of ticks; null before one ran.
  pub(crate) worst_us: Option<f64>,
}

impl GameTickSpanReading {
  /// Creates the reading of `timing`.
  pub(crate) fn of(timing: &LoopTiming) -> Self {
    Self {
      name: timing.name,
      last_us: timing.last.map(Self::in_microseconds),
      mean_us: timing.mean.map(Self::in_microseconds),
      worst_us: timing.worst.map(Self::in_microseconds),
    }
  }

  /// Converts `time` to microseconds, keeping whole nanoseconds.
  pub(crate) fn in_microseconds(time: Duration) -> f64 {
    time.as_nanos() as f64 / 1000.0
  }
}
