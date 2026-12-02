use std::time::{Duration, Instant};

use xrf_game_loop::{LoopTiming, LoopTimingSums};

/// Timing window for repeated main thread work (iterations, developer layer builds), like loop tick timings: the latest
/// time, and mean, worst and rate over about a second. Unlike the loop, a window ends by the clock at the first record
/// a second or more after it began. Windows follow one another and recording does not allocate (`LoopTimingSums`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameMainWindow {
  /// Published timings: each latest, and the last whole window means and worsts.
  timings: Vec<LoopTiming>,
  sums: LoopTimingSums,
  /// Start of the current window; `None` before the first record.
  began: Option<Instant>,
  /// Records per second in the last whole window; `None` before one ended.
  per_second: Option<f64>,
}

impl GameMainWindow {
  /// Minimum window length.
  pub(crate) const LENGTH: Duration = Duration::from_secs(1);

  /// Creates a window for timings `names`, in that order, with nothing recorded.
  pub(crate) fn new(names: &[&'static str]) -> Self {
    Self {
      timings: names.iter().copied().map(LoopTiming::named).collect(),
      sums: LoopTimingSums::new(names.len()),
      began: None,
      per_second: None,
    }
  }

  /// Returns the published timings in name order.
  pub(crate) fn get_timings(&self) -> &[LoopTiming] {
    &self.timings
  }

  /// Returns records per second in the last whole window; `None` before one ended.
  pub(crate) fn get_per_second(&self) -> Option<f64> {
    self.per_second
  }

  /// Records `times` in timing order at `now`, ending the window when it began `LENGTH` or more before. The first
  /// record starts the first window, so that window counts one extra record.
  pub(crate) fn record(&mut self, now: Instant, times: impl IntoIterator<Item = Duration>) {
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
