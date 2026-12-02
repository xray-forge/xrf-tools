use std::fmt;

/// Hold name, such as the developer pause, so releasing one requester's hold never releases another's and the pace can
/// name holders.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LoopPauseReason(&'static str);

impl LoopPauseReason {
  /// Creates hold `name` as written in a sentence, such as `developer` or `menu`.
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
