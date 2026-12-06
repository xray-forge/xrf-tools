use std::time::{Duration, Instant};

/// Span being timed; dropping it writes the elapsed time. Untimed spans never read the clock.
#[must_use = "a span is timed until this is dropped"]
#[derive(Debug)]
pub struct LoopSpanTimed<'a> {
  started: Option<LoopSpanStart<'a>>,
}

/// Target time slot and start instant of a timed span.
#[derive(Debug)]
struct LoopSpanStart<'a> {
  time: &'a mut Duration,
  at: Instant,
}

impl<'a> LoopSpanTimed<'a> {
  /// Starts timing into `time`, or nothing when `None`.
  pub(crate) fn start(time: Option<&'a mut Duration>) -> Self {
    Self {
      started: time.map(|time| LoopSpanStart {
        time,
        at: Instant::now(),
      }),
    }
  }
}

impl Drop for LoopSpanTimed<'_> {
  fn drop(&mut self) {
    if let Some(LoopSpanStart { time, at }) = self.started.take() {
      *time = at.elapsed();
    }
  }
}
