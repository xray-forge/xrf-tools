use xrf_game_archive::Archived;

/// Turn of a path, walked to in a straight line from the one before (Detour's straight path vertex).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub struct PathTurn {
  /// Node in whose middle the way turns, X-Ray's `level_vertex_id`.
  #[archived(required)]
  pub level_vertex: u32,
}
