use serde::Serialize;
use xrf_game_loop::{LoopTiming, LoopTimings};

use crate::timing::game_tick_span_reading::GameTickSpanReading;
use crate::timing::game_tick_times::GameTickTimes;

/// Loop tick costs as agents read them in status `loop`, from `GameTickTimes`: each span (tick, step, systems, frame
/// assembly) and lateness in microseconds over the last second, with the count of ticks more than a tick late. Unknown
/// figures are null; without a loop read the spans are empty.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameTickTimesReading {
  /// Ticks covered by the means, worsts and late count; null before the first second of ticks.
  pub(crate) window_ticks: Option<u32>,
  /// Tick length, past which a tick began late; null without a loop read.
  pub(crate) tick_length_us: Option<f64>,
  /// Tick, step, each system span and frame, in that order.
  pub(crate) spans: Vec<GameTickSpanReading>,
  /// Delay between a tick's due instant and the start of its work.
  pub(crate) lateness: GameTickSpanReading,
  /// Ticks in the window that began more than a tick late; null before the first second of ticks.
  pub(crate) late_ticks: Option<u32>,
}

impl GameTickTimesReading {
  /// Creates the reading of `times`, as the readouts show them; every figure null and no spans when none were read.
  pub(crate) fn of(times: Option<&GameTickTimes>) -> Self {
    let Some(times) = times else {
      return Self {
        window_ticks: None,
        tick_length_us: None,
        spans: Vec::new(),
        lateness: GameTickSpanReading::of(&LoopTiming::named(LoopTimings::LATENESS)),
        late_ticks: None,
      };
    };
    let timings: &LoopTimings = times.get_timings();

    Self {
      window_ticks: timings.window,
      tick_length_us: Some(GameTickSpanReading::in_microseconds(timings.step)),
      spans: timings.spans.iter().map(GameTickSpanReading::of).collect(),
      lateness: GameTickSpanReading::of(&timings.lateness),
      late_ticks: timings.late_ticks,
    }
  }
}
