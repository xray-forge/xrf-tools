use std::time::Duration;

use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing::LoopTiming;
use crate::timing::loop_timing_sums::LoopTimingSums;
use crate::timing::loop_timings::LoopTimings;

/// Loop thread tick time aggregation: each tick's times become the latest at once and are summed over a one-second
/// window (`LoopTimingSums`), whose end publishes means, worsts and the late count. Recording allocates nothing.
#[derive(Clone, Debug)]
pub(crate) struct LoopTimingWindow {
  /// Ticks per window.
  length: u32,
  /// Running sums of tick, step, spans and frame, in published order.
  spans: LoopTimingSums,
  lateness: LoopTimingSums,
  /// Ticks in the running window that began more than a tick late.
  late: u32,
  /// Published timings.
  timings: LoopTimings,
}

impl LoopTimingWindow {
  /// Creates a one-second window, at least one tick, for a loop with step `step` and state spans `spans`.
  pub(crate) fn new(spans: &[LoopSpan], step: Duration) -> Self {
    debug_assert!(
      spans.iter().enumerate().all(|(index, span)| span.get_index() == index),
      "a state lists each span at its own index"
    );

    let length: u32 = u32::try_from(Duration::from_secs(1).as_nanos() / step.as_nanos().max(1))
      .unwrap_or(u32::MAX)
      .max(1);
    let names: Vec<LoopTiming> = std::iter::once(LoopTimings::TICK)
      .chain(std::iter::once(LoopTimings::STEP))
      .chain(spans.iter().map(LoopSpan::get_name))
      .chain(std::iter::once(LoopTimings::FRAME))
      .map(LoopTiming::named)
      .collect();

    Self {
      length,
      spans: LoopTimingSums::new(names.len()),
      lateness: LoopTimingSums::new(1),
      late: 0,
      timings: LoopTimings {
        window: None,
        spans: names,
        lateness: LoopTiming::named(LoopTimings::LATENESS),
        late_ticks: None,
        step,
      },
    }
  }

  /// Returns the published timings: latest tick times, and the last full window's means, worsts and late count.
  pub(crate) fn get_timings(&self) -> &LoopTimings {
    &self.timings
  }

  /// Records one tick's `times`, ending the window on its last tick.
  pub(crate) fn record(&mut self, times: &LoopTickTimes) {
    self.spans.record(
      &mut self.timings.spans,
      [times.tick, times.step]
        .into_iter()
        .chain(times.spans.iter().copied())
        .chain(std::iter::once(times.frame)),
    );
    self.lateness.record(
      std::slice::from_mut(&mut self.timings.lateness),
      std::iter::once(times.lateness),
    );

    if times.lateness > self.timings.step {
      self.late += 1;
    }

    if self.spans.get_count() >= self.length {
      self.end();
    }
  }

  /// Publishes the running window's means, worsts and late count, and starts the next.
  fn end(&mut self) {
    self.timings.window = self.spans.end(&mut self.timings.spans);
    self.lateness.end(std::slice::from_mut(&mut self.timings.lateness));
    self.timings.late_ticks = Some(self.late);
    self.late = 0;
  }
}
