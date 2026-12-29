use xrf_game_serialization::StateSerialize;

/// Edge between two vertices of a [`crate::LevelGraph`].
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct LevelGraphEdge {
  /// Place of the target vertex in the level's graph.
  pub to: u32,
  /// Length along the ground in metres.
  pub distance: f32,
}
