use std::time::{Duration, Instant};

use xrf_game_loop::{LoopTiming, LoopTimingSums};

/// What the main thread keeps of something it does again and again (an iteration, the developer layer's build), as the
/// loop keeps its ticks: each time's latest at once, and the mean and worst of each over a window of about a second,
/// with how often it came a second in that window. Unlike the loop's, whose ticks keep a pace, a window here ends by the
/// clock, at the first record a second or more after it began, so it holds what came in that time however often that
/// was. Windows follow one another rather than slide; nothing allocates as one is recorded (`LoopTimingSums`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameMainWindow {
  /// The timings as published: each latest, and the last whole window's means and worsts.
  timings: Vec<LoopTiming>,
  sums: LoopTimingSums,
  /// When the window running began, none before the first record.
  began: Option<Instant>,
  /// How many records a second the last whole window held, none before one ended.
  per_second: Option<f64>,
}

impl GameMainWindow {
  /// How long a window runs at least.
  pub(crate) const LENGTH: Duration = Duration::from_secs(1);

  /// The window of the timings `names`, in that order, nothing recorded yet.
  pub(crate) fn new(names: &[&'static str]) -> Self {
    Self {
      timings: names.iter().copied().map(LoopTiming::named).collect(),
      sums: LoopTimingSums::new(names.len()),
      began: None,
      per_second: None,
    }
  }

  /// The timings as published, in the order named.
  pub(crate) fn get_timings(&self) -> &[LoopTiming] {
    &self.timings
  }

  /// How many records a second the last whole window held, none before one ended.
  pub(crate) fn get_per_second(&self) -> Option<f64> {
    self.per_second
  }

  /// Takes one record's `times`, in the timings' order, made at `now`; ends the window where it began `LENGTH` or more
  /// before. The first record begins the first window, so that window counts one record more than its length held.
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
