use xrf_game_archive::Archived;

/// A place a path turns at, walked to in a straight line from the turn before it (Detour's straight path vertex).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub struct PathTurn {
  /// Node whose middle the way turns at. xray16: `level_vertex_id`.
  #[archived(required)]
  pub level_vertex: u32,
}
