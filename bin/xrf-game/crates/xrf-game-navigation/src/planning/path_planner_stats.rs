/// Counts of a planning step's work, the same on every machine.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PathPlannerStats {
  /// Legs searched, those without a way included.
  pub searches: usize,
  /// Portals and clusters the searches expanded.
  pub expanded: usize,
  /// Creatures whose leg is left for a later tick.
  pub waiting: usize,
}
