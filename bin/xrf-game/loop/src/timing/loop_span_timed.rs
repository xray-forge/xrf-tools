use std::time::{Duration, Instant};

/// A span being timed: dropped, it writes how long it stood into its span's time. One that times into nothing read no
/// clock as it started and reads none as it ends.
#[must_use = "a span is timed until this is dropped"]
#[derive(Debug)]
pub struct LoopSpanTimed<'a> {
  started: Option<LoopSpanStart<'a>>,
}

/// Where a timed span writes its time, and when it started.
#[derive(Debug)]
struct LoopSpanStart<'a> {
  time: &'a mut Duration,
  at: Instant,
}

impl<'a> LoopSpanTimed<'a> {
  /// A span timed from now into `time`, or into nothing where there is none.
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
