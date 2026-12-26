use std::time::Duration;

/// Published timing of one part of the tick: its latest time, and mean and worst over the last window.
///
/// The latest is `None` before the first tick, and mean and worst before the first window ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoopTiming {
  pub name: &'static str,
  pub last: Option<Duration>,
  pub mean: Option<Duration>,
  pub worst: Option<Duration>,
}

impl LoopTiming {
  /// Creates an untimed timing named `name`.
  pub fn named(name: &'static str) -> Self {
    Self {
      name,
      ..Self::default()
    }
  }
}
