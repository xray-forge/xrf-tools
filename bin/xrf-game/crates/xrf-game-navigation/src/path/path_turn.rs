use xrf_game_serialization::StateSerialize;

/// Turn of a path, walked to in a straight line from the one before (Detour's straight path vertex).
#[derive(Clone, Copy, Debug, Eq, PartialEq, StateSerialize)]
pub struct PathTurn {
  /// Node in whose middle the way turns, X-Ray's `level_vertex_id`.
  #[state(required)]
  pub level_vertex: u32,
}
