/// The levels whose changers lie within reach of the player along the game graph, each with its path there, nearest
/// first, as one search found them; the level stood on is not among them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameLevelDistances {
  /// Each level's graph name and path in meters, nearest first.
  pub(crate) levels: Vec<(String, f32)>,
}

impl GameLevelDistances {
  /// Returns the path to level `name`'s changer, named in any case; `None` for a level out of reach.
  pub(crate) fn find(&self, name: &str) -> Option<f32> {
    self
      .levels
      .iter()
      .find(|(level, _)| level.eq_ignore_ascii_case(name))
      .map(|(_, distance)| *distance)
  }

  /// Returns how many levels lie nearer than level `name`, named in any case; `None` for a level out of reach.
  pub(crate) fn rank(&self, name: &str) -> Option<usize> {
    self
      .levels
      .iter()
      .position(|(level, _)| level.eq_ignore_ascii_case(name))
  }
}
