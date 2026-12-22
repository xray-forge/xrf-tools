use xrf_game_archive::Archived;

/// A path's place in the queue for its next leg.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Archived)]
pub struct LegRequest {
  /// Tick it was asked for, kept when the goal changes meanwhile, so one after a moving goal keeps its place.
  #[archived(required)]
  pub since: u64,
  /// Whether the leg starts a new way from where the creature stands, rather than goes on from the last turn.
  pub is_restart: bool,
}
