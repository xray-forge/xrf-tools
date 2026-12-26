use std::time::Duration;

/// Timings of one tick on the loop thread, reused every tick so timing allocates nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LoopTickTimes {
  pub tick: Duration,
  pub step: Duration,
  /// Time per state span, by index.
  pub spans: Vec<Duration>,
  pub frame: Duration,
  /// Refresh of the subscribed models after the frame.
  pub models: Duration,
  pub lateness: Duration,
}

impl LoopTickTimes {
  /// Creates zeroed times for `spans` spans.
  pub(crate) fn new(spans: usize) -> Self {
    Self {
      spans: vec![Duration::ZERO; spans],
      ..Self::default()
    }
  }
}
