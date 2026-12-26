/// Source that sends a creature somewhere, the strongest first. The strongest moves the creature, and its path is
/// searched before those of weaker ones.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MoveSource {
  /// Another creature it makes way for.
  GiveWay,
  /// Slot in a squad's formation.
  Formation,
  /// Patrol it walks.
  Patrol,
}

impl MoveSource {
  /// Returns the name shown in tools.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::GiveWay => "give way",
      Self::Formation => "formation",
      Self::Patrol => "patrol",
    }
  }
}
