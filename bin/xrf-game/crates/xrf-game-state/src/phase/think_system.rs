/// System of the think phase, in step order: creatures' sources decide where each would go and what it would do, then
/// one of them is picked and its way searched. Nobody moves meanwhile, so all think over the same tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThinkSystem {
  /// Patrol followers choosing the next point of their routes.
  Patrol,
  /// A squad's followers sent to their formation slots.
  Formation,
  /// Every creature gathered where it stands, for the systems after it to find who is near whom.
  Crowd,
  /// Creatures blocked on their way asking those in it to stand aside.
  GiveWay,
  /// Creatures told to attack working their triggers.
  Attack,
  /// The paths of creatures that go somewhere, kept up and searched.
  Path,
  /// Each creature's intent, written whole from the strongest of its sources.
  Intent,
}
