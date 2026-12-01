/// What the A-Life panel asked of the game: to inspect the object of a row clicked, by its place among the rows the
/// game last filled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeveloperAlifeAsk {
  /// The online object of this row of the nearest objects.
  Object(usize),
  /// The squad of this row of the squads near.
  Squad(usize),
  /// The object of this row of the events, the newest first.
  Event(usize),
}
