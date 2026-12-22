/// System of the think phase, in step order: creatures' sources decide where each would go and what it would do, then
/// one of them is picked. Nobody moves meanwhile, so all think over the same tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThinkSystem {
  /// Patrol followers choosing the next point of their routes.
  Patrol,
  /// A squad's followers sent to their formation slots.
  Formation,
  /// Creatures told to attack working their triggers.
  Attack,
  /// Each creature's intent, written whole from the strongest of its sources.
  Intent,
}
