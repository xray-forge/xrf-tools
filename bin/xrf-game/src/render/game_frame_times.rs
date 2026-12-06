use std::collections::VecDeque;
use std::time::Duration;

/// Recent view frame times: milliseconds between presented frames, oldest first, over about the last `KEPT`, taken from
/// each frame report.
#[derive(Debug, Default)]
pub(crate) struct GameFrameTimes {
  times: VecDeque<f32>,
  /// Sum of the held milliseconds.
  total: f32,
}

impl GameFrameTimes {
  /// History length kept; the oldest frames are dropped first.
  pub(crate) const KEPT: Duration = Duration::from_secs(10);

  /// Returns the span of `seconds` to read; `None` when not above 0 or longer than `KEPT`.
  pub(crate) fn check_span(seconds: f32) -> Option<Duration> {
    (seconds > 0.0 && seconds <= Self::KEPT.as_secs_f32()).then(|| Duration::from_secs_f32(seconds))
  }

  /// Appends a report's `times`, dropping the oldest past `KEPT`.
  pub(crate) fn push(&mut self, times: &[f32]) {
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

    // A sum kept by adding and taking away drifts; nothing held is none.
    if self.times.is_empty() {
      self.total = 0.0;
    }
  }

  /// Returns a copy of the newest frames within `span`, oldest first, so the lock is released before sorting.
  pub(crate) fn read(&self, span: Duration) -> Vec<f32> {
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
