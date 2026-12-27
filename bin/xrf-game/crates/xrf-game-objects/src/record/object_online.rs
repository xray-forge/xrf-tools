use xrf_game_serialization::StateSerialize;

/// Online row: the object is near enough the actor for online systems (models, physics, AI).
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct ObjectOnline {
  /// Tick it went online.
  pub since: u64,
}
