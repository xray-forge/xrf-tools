/// Request to inspect the object of a clicked row, by its index in the rows the game last filled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DevtoolsAlifeRequest {
  /// Row of the nearest online objects.
  Object(usize),
  /// Row of the nearby squads.
  Squad(usize),
  /// Row of the events, newest first.
  Event(usize),
}
