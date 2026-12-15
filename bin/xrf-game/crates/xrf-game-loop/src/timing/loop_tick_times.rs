use std::time::Duration;

/// One tick's timings on the loop thread: the whole tick, the state's step, each span, frame assembly and the
/// subscriptions' models, plus how late the tick began. Reused every tick, so timing allocates nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LoopTickTimes {
  pub tick: Duration,
  pub step: Duration,
  /// Time per state span, by index.
  pub spans: Vec<Duration>,
  pub frame: Duration,
  /// Subscriptions' refresh after the frame.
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
