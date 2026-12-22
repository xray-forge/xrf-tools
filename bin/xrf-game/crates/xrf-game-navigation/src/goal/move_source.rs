/// What sends a creature somewhere, the strongest first: it moves the creature while it asks, and its path is searched
/// before the weaker ones'.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MoveSource {
  /// Its slot in a squad's formation.
  Formation,
  /// The patrol it walks.
  Patrol,
}
