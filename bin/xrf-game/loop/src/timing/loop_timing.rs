use std::time::Duration;

/// One timed part of the loop's tick as published: its name, its latest time, and its mean and worst over the last
/// window of ticks. The latest is none before the first tick, the mean and the worst before the first window ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoopTiming {
  pub name: &'static str,
  pub last: Option<Duration>,
  pub mean: Option<Duration>,
  pub worst: Option<Duration>,
}

impl LoopTiming {
  /// `name`, not timed yet.
  pub fn named(name: &'static str) -> Self {
    Self {
      name,
      ..Self::default()
    }
  }
}
