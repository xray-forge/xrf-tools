use std::time::{Duration, Instant};

use xrf_game_loop::{LoopTiming, LoopTimingSums};

/// Timing window of repeated main thread work, with the latest time, and the mean, worst and rate over about a second.
///
/// A window ends at the first record a second or more after it began, and the next one follows at once. Recording does
/// not allocate (`LoopTimingSums`).
#[derive(Clone, Debug, PartialEq)]
pub struct GameMainWindow {
  /// Published timings: the latest times, and the means and worsts of the last whole window.
  timings: Vec<LoopTiming>,
  sums: LoopTimingSums,
  /// Start of the current window; `None` before the first record.
  began: Option<Instant>,
  /// Records per second of the last whole window; `None` before one ended.
  per_second: Option<f64>,
}

impl GameMainWindow {
  /// Shortest length of a window.
  pub const LENGTH: Duration = Duration::from_secs(1);

  /// Creates an empty window for the timings `names`, in that order.
  pub fn new(names: &[&'static str]) -> Self {
    Self {
      timings: names.iter().copied().map(LoopTiming::named).collect(),
      sums: LoopTimingSums::new(names.len()),
      began: None,
      per_second: None,
    }
  }

  /// Returns the published timings, in the order of their names.
  pub fn get_timings(&self) -> &[LoopTiming] {
    &self.timings
  }

  /// Returns the records per second of the last whole window, or `None` before one ended.
  pub fn get_per_second(&self) -> Option<f64> {
    self.per_second
  }

  /// Records `times`, in the order of the names, at `now`, and ends the window once it is `LENGTH` long.
  ///
  /// The first window counts one extra record, the one that starts it.
  pub fn record(&mut self, now: Instant, times: impl IntoIterator<Item = Duration>) {
    self.sums.record(&mut self.timings, times);

    let began: Instant = *self.began.get_or_insert(now);
    let length: Duration = now.saturating_duration_since(began);

    if length < Self::LENGTH {
      return;
    }

    if let Some(count) = self.sums.end(&mut self.timings) {
      self.per_second = Some(f64::from(count) / length.as_secs_f64());
    }

    self.began = Some(now);
  }
}
