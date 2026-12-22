/// What sends a creature somewhere, the strongest first: it moves the creature while it asks, and its path is searched
/// before the weaker ones'.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MoveSource {
  /// Another creature it makes way for.
  GiveWay,
  /// Its slot in a squad's formation.
  Formation,
  /// The patrol it walks.
  Patrol,
}

impl MoveSource {
  /// Returns the name tools show it by.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::GiveWay => "give way",
      Self::Formation => "formation",
      Self::Patrol => "patrol",
    }
  }
}
