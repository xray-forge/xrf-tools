use crate::play::game_level_distance::GameLevelDistance;

/// The levels whose changers lie within reach of the player along the game graph, each with its path there, nearest
/// first, as one search found them; the level stood on is not among them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameLevelDistances {
  /// Nearest first.
  pub(crate) levels: Vec<GameLevelDistance>,
}

impl GameLevelDistances {
  /// Returns the path to level `name`'s changer, named in any case; `None` for a level out of reach.
  pub(crate) fn find(&self, name: &str) -> Option<f32> {
    self
      .levels
      .iter()
      .find(|level| level.name.eq_ignore_ascii_case(name))
      .map(|level| level.distance)
  }

  /// Returns how many levels lie nearer than level `name`, named in any case; `None` for a level out of reach.
  pub(crate) fn rank(&self, name: &str) -> Option<usize> {
    self
      .levels
      .iter()
      .position(|level| level.name.eq_ignore_ascii_case(name))
  }
}
