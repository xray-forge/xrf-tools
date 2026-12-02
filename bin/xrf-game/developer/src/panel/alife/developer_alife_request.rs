/// A-Life panel request: inspect the object of a clicked row, by its index in the rows the game last filled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeveloperAlifeRequest {
  /// Online object at this nearest-objects row.
  Object(usize),
  /// Squad at this nearby-squads row.
  Squad(usize),
  /// Object at this event row, newest first.
  Event(usize),
}
