use serde::Serialize;
use xrf_game_loop::{LoopTiming, LoopTimings};

use crate::timing::game_tick_span_reading::GameTickSpanReading;
use crate::timing::game_tick_times::GameTickTimes;

/// What the loop's ticks cost, as an agent reads it in the status's `loop`, from the figures the frame readout, the
/// graphics panel and `tick_times` show (`GameTickTimes`): each span of the tick (the whole tick, the step, each system,
/// the frame's assembly) and the lateness, in microseconds, over the last second of ticks, with how many of them began
/// more than a tick late. Every figure is null where not known yet; with no loop read, the spans are empty.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameTickTimesReading {
  /// The ticks the means, the worsts and the late count cover; null before the first second of ticks ran.
  pub window_ticks: Option<u32>,
  /// The time between two ticks, past which a tick began late; null with no loop read.
  pub tick_length_us: Option<f64>,
  /// The tick, the step, each system's span and the frame, in that order.
  pub spans: Vec<GameTickSpanReading>,
  /// How far after its due instant a tick's work began.
  pub lateness: GameTickSpanReading,
  /// The ticks of the window that began more than a tick late; null before the first second of ticks ran.
  pub late_ticks: Option<u32>,
}

impl GameTickTimesReading {
  /// The reading of `times`, as the readouts show them; every figure null and no span where none were read.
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
