use std::time::Duration;

use crate::timing::loop_timing::LoopTiming;

/// Sums of a list of timings over the running window.
///
/// A recorded time becomes the latest at once; the window's end sets means and worsts. Windows follow each other rather
/// than slide, so recording keeps no history and allocates nothing. The caller ends each window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoopTimingSums {
  /// Running sum per timing, in timing order.
  sums: Vec<LoopTimingSum>,
  /// Records in the running window so far.
  count: u32,
}

/// Running window sum of one timing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct LoopTimingSum {
  total: Duration,
  worst: Duration,
}

impl LoopTimingSums {
  /// Creates empty sums for `timings` timings.
  pub fn new(timings: usize) -> Self {
    Self {
      sums: vec![LoopTimingSum::default(); timings],
      count: 0,
    }
  }

  /// Records `times` in timing order as the latest and into the sums.
  ///
  /// Extra times are ignored; a timing without one keeps its latest.
  pub fn record(&mut self, timings: &mut [LoopTiming], times: impl IntoIterator<Item = Duration>) {
    for ((sum, timing), time) in self.sums.iter_mut().zip(timings.iter_mut()).zip(times) {
      timing.last = Some(time);
      sum.total += time;
      sum.worst = sum.worst.max(time);
    }

    self.count += 1;
  }

  /// Returns the records in the running window.
  pub fn get_count(&self) -> u32 {
    self.count
  }

  /// Ends the running window, writing means and worsts into `timings`, and returns its record count.
  ///
  /// An empty window returns `None` and leaves `timings` unchanged.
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
