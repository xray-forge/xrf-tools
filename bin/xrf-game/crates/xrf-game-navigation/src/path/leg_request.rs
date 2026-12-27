use xrf_game_serialization::StateSerialize;

/// Place of a path in the queue for its next leg.
#[derive(Clone, Copy, Debug, Eq, PartialEq, StateSerialize)]
pub struct LegRequest {
  /// Tick of the request, kept when the goal changes, so a path after a moving goal keeps its place.
  #[state(required)]
  pub since: u64,
  /// Whether the leg starts a new way from the creature rather than go on from the last turn.
  pub is_restart: bool,
}
