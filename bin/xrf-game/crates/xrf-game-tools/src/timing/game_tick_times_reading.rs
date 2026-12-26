use serde::Serialize;
use xrf_game_loop::{LoopTiming, LoopTimings};

use crate::timing::game_tick_span_reading::GameTickSpanReading;
use crate::timing::game_tick_times::GameTickTimes;

/// Loop tick costs as agents read them in the status field `loop`, in microseconds over the last second.
///
/// Unknown figures are null, and the spans are empty when the loop was not read.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameTickTimesReading {
  /// Ticks covered by the means, worsts and late count; null before the first second of ticks.
  pub(crate) window_ticks: Option<u32>,
  /// Tick length, and the lateness past which a tick counts as late; null when the loop was not read.
  pub(crate) tick_length_us: Option<f64>,
  /// Tick, step, each system span and frame, in that order.
  pub(crate) spans: Vec<GameTickSpanReading>,
  /// Delay between a tick's due time and the start of its work.
  pub(crate) lateness: GameTickSpanReading,
  /// Ticks in the window that began more than a tick late; null before the first second of ticks.
  pub(crate) late_ticks: Option<u32>,
}

impl GameTickTimesReading {
  /// Creates the reading of `times`, with null figures and no spans when they were not read.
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
