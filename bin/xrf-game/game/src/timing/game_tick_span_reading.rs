use std::time::Duration;

use serde::Serialize;
use xrf_game_loop::LoopTiming;

/// One timed part of the loop's tick, or of the main thread's iteration or the developer layer's build, as an agent
/// reads it, in microseconds: its latest time, and its mean and worst over the last second, each null where not known
/// yet.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameTickSpanReading {
  /// The span's name, as the readouts show it.
  pub name: &'static str,
  /// Its latest time; null before the first tick.
  pub last_us: Option<f64>,
  /// Its mean over the last second of ticks; null before one ran.
  pub mean_us: Option<f64>,
  /// Its worst over the last second of ticks; null before one ran.
  pub worst_us: Option<f64>,
}

impl GameTickSpanReading {
  /// The reading of `timing`.
  pub(crate) fn of(timing: &LoopTiming) -> Self {
    Self {
      name: timing.name,
      last_us: timing.last.map(Self::in_microseconds),
      mean_us: timing.mean.map(Self::in_microseconds),
      worst_us: timing.worst.map(Self::in_microseconds),
    }
  }

  /// `time` in microseconds, whole nanoseconds kept.
  pub(crate) fn in_microseconds(time: Duration) -> f64 {
    time.as_nanos() as f64 / 1000.0
  }
}
