use std::time::Duration;

use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing::LoopTiming;
use crate::timing::loop_timings::LoopTimings;

/// What the loop's thread keeps of its ticks' times: each tick's written as the latest at once, and summed over a
/// window of a second's ticks, whose end makes each mean and worst and the late count what it publishes until the next
/// window ends. Windows follow one another rather than slide, so a tick costs a sum and a comparison a time and no
/// list of past ticks is kept; everything is sized as it is made, so recording a tick allocates nothing.
#[derive(Clone, Debug)]
pub(crate) struct LoopTimingWindow {
  /// The ticks a window holds.
  length: u32,
  /// The ticks the window running holds so far.
  ticks: u32,
  /// The window running's sums of the tick, the step, the state's spans and the frame, in their published order.
  spans: Vec<LoopTimingSum>,
  lateness: LoopTimingSum,
  /// The window running's ticks that began late by more than a tick's length.
  late: u32,
  /// What is published.
  timings: LoopTimings,
}

/// What a window running has summed of one timing.
#[derive(Clone, Copy, Debug, Default)]
struct LoopTimingSum {
  total: Duration,
  worst: Duration,
}

impl LoopTimingWindow {
  /// The window of a loop ticking every `step` whose state names `spans`, as long as the ticks of a second, at least one.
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
      ticks: 0,
      spans: vec![LoopTimingSum::default(); names.len()],
      lateness: LoopTimingSum::default(),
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

  /// What it publishes: the latest tick's times, and the last whole window's means, worsts and late count.
  pub(crate) fn get_timings(&self) -> &LoopTimings {
    &self.timings
  }

  /// Takes one tick's `times`, ending the window where it is the window's last.
  pub(crate) fn record(&mut self, times: &LoopTickTimes) {
    let spans = [times.tick, times.step]
      .into_iter()
      .chain(times.spans.iter().copied())
      .chain(std::iter::once(times.frame));

    for ((sum, timing), time) in self.spans.iter_mut().zip(self.timings.spans.iter_mut()).zip(spans) {
      Self::add(sum, timing, time);
    }

    Self::add(&mut self.lateness, &mut self.timings.lateness, times.lateness);

    if times.lateness > self.timings.step {
      self.late += 1;
    }

    self.ticks += 1;

    if self.ticks >= self.length {
      self.end();
    }
  }

  /// Writes `time` as `timing`'s latest and adds it to `sum`.
  fn add(sum: &mut LoopTimingSum, timing: &mut LoopTiming, time: Duration) {
    timing.last = Some(time);
    sum.total += time;
    sum.worst = sum.worst.max(time);
  }

  /// Publishes the window running's means, worsts and late count, and starts the next.
  fn end(&mut self) {
    let ticks: u32 = self.ticks;
    let close = |sum: &mut LoopTimingSum, timing: &mut LoopTiming| {
      timing.mean = Some(sum.total / ticks);
      timing.worst = Some(sum.worst);
      *sum = LoopTimingSum::default();
    };

    for (sum, timing) in self.spans.iter_mut().zip(self.timings.spans.iter_mut()) {
      close(sum, timing);
    }

    close(&mut self.lateness, &mut self.timings.lateness);
    self.timings.window = Some(ticks);
    self.timings.late_ticks = Some(self.late);
    self.ticks = 0;
    self.late = 0;
  }
}
