use std::fmt;

/// Name of a hold, such as the developer pause, so releasing it never releases another requester's.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LoopPauseReason(&'static str);

impl LoopPauseReason {
  /// Creates hold `name` as shown in a sentence, such as `developer` or `menu`.
  pub const fn new(name: &'static str) -> Self {
    Self(name)
  }

  /// Returns the hold name.
  pub fn get_name(&self) -> &'static str {
    self.0
  }
}

impl fmt::Display for LoopPauseReason {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.0)
  }
}
