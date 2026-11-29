use std::collections::VecDeque;
use std::time::Duration;

/// The view's recent frame times: the milliseconds between each two presented frames, oldest first, over about the
/// last `KEPT`, taken from each frame report as the renderer sends it.
#[derive(Debug, Default)]
pub(crate) struct GameFrameTimes {
  times: VecDeque<f32>,
  /// The milliseconds held, summed.
  total: f32,
}

impl GameFrameTimes {
  /// How much of the past it holds, the oldest frames let go first.
  pub(crate) const KEPT: Duration = Duration::from_secs(10);

  /// The span of `seconds` to read, none for one not above 0 or past what is kept: whoever asks for the frames gives
  /// the seconds, so none is read over more than it holds.
  pub(crate) fn check_span(seconds: f32) -> Option<Duration> {
    (seconds > 0.0 && seconds <= Self::KEPT.as_secs_f32()).then(|| Duration::from_secs_f32(seconds))
  }

  /// Adds a report's `times` at the end, letting go of the oldest past `KEPT`.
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

  /// The newest frames that fit in `span`, oldest first: copied, so the sink's lock is let go before they are sorted.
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
