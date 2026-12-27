/// Counts of a give-way step's work, the same on every machine.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GiveWayStats {
  /// Blocked creatures whose way was looked at.
  pub blocked: usize,
  /// Nodes visited for places to stand aside.
  pub visited: usize,
  /// Blocked creatures left for a later tick.
  pub waiting: usize,
}
