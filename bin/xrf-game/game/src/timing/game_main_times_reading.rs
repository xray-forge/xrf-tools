use serde::Serialize;

use crate::timing::game_main_times::GameMainTimes;
use crate::timing::game_tick_span_reading::GameTickSpanReading;

/// What the main thread's work costs, as an agent reads it in the status's `main`, from the figures the frame readout,
/// the graphics panel and `main_times` show (`GameMainTimes`): the iteration (its wait for events left out) and each of
/// its parts, and the developer layer's build and each of its parts, in microseconds over the last second, with how
/// many times a second each came. Every figure is null where not known yet; the spans are always listed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameMainTimesReading {
  /// How many times the main thread woke a second over the last second; null before one ran.
  pub wakeups_per_s: Option<f64>,
  /// The iteration, then its events, flow, console, layers update and draw.
  pub spans: Vec<GameTickSpanReading>,
  /// How many times the developer layer was built a second over the last second; null before one ran.
  pub builds_per_s: Option<f64>,
  /// The build, then its game side, egui run and tessellation.
  pub builds: Vec<GameTickSpanReading>,
}

impl GameMainTimesReading {
  /// The reading of `times`, as the readouts show them.
  pub(crate) fn of(times: &GameMainTimes) -> Self {
    Self {
      wakeups_per_s: times.get_wakeups_per_second(),
      spans: times.get_iterations().iter().map(GameTickSpanReading::of).collect(),
      builds_per_s: times.get_builds_per_second(),
      builds: times.get_builds().iter().map(GameTickSpanReading::of).collect(),
    }
  }
}
