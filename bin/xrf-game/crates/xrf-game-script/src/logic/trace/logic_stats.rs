use std::fmt;
use std::iter::Sum;

/// Counts of the work of a rule, a transition or all of them since the game's start or load.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LogicStats {
  /// Times that its trigger came.
  pub triggered: u64,
  /// Times its condition was evaluated. The rest of the triggers came in vain: a rule that has run its once, or a
  /// transition out of a state that its state machine is not in, or one that another was taken before.
  pub evaluated: u64,
  /// Times its actions ran. A rule that waits for its condition alone does not fire again while that stays true.
  pub fired: u64,
}

impl fmt::Display for LogicStats {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let Self {
      triggered,
      evaluated,
      fired,
    } = self;

    write!(formatter, "triggered {triggered}, evaluated {evaluated}, fired {fired}")
  }
}

impl Sum for LogicStats {
  fn sum<I: Iterator<Item = Self>>(counts: I) -> Self {
    counts.fold(Self::default(), |sum, next| Self {
      triggered: sum.triggered + next.triggered,
      evaluated: sum.evaluated + next.evaluated,
      fired: sum.fired + next.fired,
    })
  }
}
