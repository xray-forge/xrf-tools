use serde::Serialize;
use xrf_game_presentation::GameMainTimes;

use crate::timing::game_tick_span_reading::GameTickSpanReading;

/// Main thread costs as agents read them in status `main`, from `GameMainTimes`: iteration (without the event wait) and
/// parts, and overlay build and parts, in microseconds over the last second with rates per second. Unknown
/// figures are null; spans are always listed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameMainTimesReading {
  /// Main thread wakeups per second over the last second; null before one ran.
  pub(crate) wakeups_per_s: Option<f64>,
  /// Iteration, then events, flow, console, layers update and draw.
  pub(crate) spans: Vec<GameTickSpanReading>,
  /// Overlay builds per second over the last second; null before one ran.
  pub(crate) builds_per_s: Option<f64>,
  /// Build, then game side, egui run and tessellation.
  pub(crate) builds: Vec<GameTickSpanReading>,
}

impl GameMainTimesReading {
  /// Creates the reading of `times`, as the readouts show them.
  pub(crate) fn of(times: &GameMainTimes) -> Self {
    Self {
      wakeups_per_s: times.get_wakeups_per_second(),
      spans: times.get_iterations().iter().map(GameTickSpanReading::of).collect(),
      builds_per_s: times.get_builds_per_second(),
      builds: times.get_builds().iter().map(GameTickSpanReading::of).collect(),
    }
  }
}
