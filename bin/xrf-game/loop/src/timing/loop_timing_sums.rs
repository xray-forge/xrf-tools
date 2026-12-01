use std::time::Duration;

use crate::timing::loop_timing::LoopTiming;

/// What a window running has summed of a list of timings, beside the timings it publishes into: each time recorded is
/// written as its timing's latest at once and added to its sum, and the window's end makes each mean and worst. Windows
/// follow one another rather than slide, so a record costs a sum and a comparison a time and no list of past times is
/// kept; the sums are sized as they are made, so recording allocates nothing. Whoever ends a window sets its length:
/// the loop after a second's ticks, the main thread after a second of its own clock.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoopTimingSums {
  /// The window running's sum of each timing, in the timings' order.
  sums: Vec<LoopTimingSum>,
  /// The records the window running holds so far.
  count: u32,
}

/// What a window running has summed of one timing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct LoopTimingSum {
  total: Duration,
  worst: Duration,
}

impl LoopTimingSums {
  /// The sums of `timings` timings, nothing recorded yet.
  pub fn new(timings: usize) -> Self {
    Self {
      sums: vec![LoopTimingSum::default(); timings],
      count: 0,
    }
  }

  /// Records one time for each of `timings`, `times` in their order: each written as its timing's latest and added to
  /// its sum. A time past the sums' end is let go, and a timing given no time keeps its latest and sums nothing.
  pub fn record(&mut self, timings: &mut [LoopTiming], times: impl IntoIterator<Item = Duration>) {
    for ((sum, timing), time) in self.sums.iter_mut().zip(timings.iter_mut()).zip(times) {
      timing.last = Some(time);
      sum.total += time;
      sum.worst = sum.worst.max(time);
    }

    self.count += 1;
  }

  /// The records the window running holds so far.
  pub fn get_count(&self) -> u32 {
    self.count
  }

  /// Ends the window running: writes each timing's mean and worst over it into `timings` and starts the next, answering
  /// how many records it held; none where it held none, which leaves `timings` as they were.
  pub fn end(&mut self, timings: &mut [LoopTiming]) -> Option<u32> {
    let count: u32 = self.count;

    if count == 0 {
      return None;
    }

    for (sum, timing) in self.sums.iter_mut().zip(timings.iter_mut()) {
      timing.mean = Some(sum.total / count);
      timing.worst = Some(sum.worst);
      *sum = LoopTimingSum::default();
    }

    self.count = 0;

    Some(count)
  }
}
