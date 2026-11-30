use std::time::Duration;

/// What one tick's work took, as the loop's thread times it: the whole tick from its commands to its witness, the
/// state's step within it, each of the state's spans within that, and the frame's assembly; and how far after its due
/// instant the tick's work began. Made once for the thread and written over every tick, so timing allocates nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LoopTickTimes {
  pub tick: Duration,
  pub step: Duration,
  /// A time for each of the state's spans, by its index.
  pub spans: Vec<Duration>,
  pub frame: Duration,
  pub lateness: Duration,
}

impl LoopTickTimes {
  /// The times of a state naming `spans` spans, all zero.
  pub(crate) fn new(spans: usize) -> Self {
    Self {
      spans: vec![Duration::ZERO; spans],
      ..Self::default()
    }
  }
}
