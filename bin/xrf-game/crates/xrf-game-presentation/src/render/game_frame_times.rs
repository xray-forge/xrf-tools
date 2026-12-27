use std::time::Duration;

use xrf_collections::VecDeque;

/// Times between presented frames in milliseconds, oldest first, over about the last `KEPT`.
#[derive(Debug, Default)]
pub struct GameFrameTimes {
  times: VecDeque<f32>,
  /// Sum of the kept times, in milliseconds.
  total: f32,
  /// Whether the newest times are of a covered picture.
  is_covered: bool,
}

impl GameFrameTimes {
  /// Length of the kept history.
  pub const KEPT: Duration = Duration::from_secs(10);

  /// Returns `seconds` as a span to read, or `None` when it is not above 0 or exceeds `KEPT`.
  pub fn check_span(seconds: f32) -> Option<Duration> {
    (seconds > 0.0 && seconds <= Self::KEPT.as_secs_f32()).then(|| Duration::from_secs_f32(seconds))
  }

  /// Appends the `times` of a report and drops the oldest past `KEPT`.
  pub fn push(&mut self, times: &[f32]) {
    let kept: f32 = Self::KEPT.as_secs_f32() * 1000.0;

    for time in times {
      self.times.push_back(*time);
      self.total += time;
    }

    while self.total > kept
      && let Some(oldest) = self.times.pop_front()
    {
      self.total -= oldest;
    }

    // A running sum drifts, so it is reset once nothing is kept.
    if self.times.is_empty() {
      self.total = 0.0;
    }
  }

  /// Notes whether the next times are of a covered picture, and drops every kept time once it shows again, so a loading
  /// view's frames never count as play.
  pub fn follow_cover(&mut self, is_covered: bool) {
    if self.is_covered && !is_covered {
      self.times.clear();
      self.total = 0.0;
    }

    self.is_covered = is_covered;
  }

  /// Returns the newest frames within `span`, oldest first, as a copy so the lock is released before sorting.
  pub fn read(&self, span: Duration) -> Vec<f32> {
    let span: f32 = span.as_secs_f32() * 1000.0;
    let mut sum: f32 = 0.0;
    let count: usize = self
      .times
      .iter()
      .rev()
      .take_while(|time| {
        sum += **time;
        sum <= span
      })
      .count();

    self.times.iter().skip(self.times.len() - count).copied().collect()
  }
}
