use crate::play::game_level_distance::GameLevelDistance;

/// Levels whose changers are within reach of the player along the game graph, without the level the player is on.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameLevelDistances {
  /// Levels, nearest first.
  pub(crate) levels: Vec<GameLevelDistance>,
}

impl GameLevelDistances {
  /// Returns the path to the changer of level `name`, in any case, or `None` when it is out of reach.
  pub(crate) fn find(&self, name: &str) -> Option<f32> {
    self
      .levels
      .iter()
      .find(|level| level.name.eq_ignore_ascii_case(name))
      .map(|level| level.distance)
  }

  /// Returns the number of levels nearer than level `name`, in any case, or `None` when it is out of reach.
  pub(crate) fn rank(&self, name: &str) -> Option<usize> {
    self
      .levels
      .iter()
      .position(|level| level.name.eq_ignore_ascii_case(name))
  }
}
