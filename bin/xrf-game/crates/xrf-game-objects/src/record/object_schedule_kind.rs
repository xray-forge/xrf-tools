use xrf_game_serialization::StateSerialize;

/// Kind of an object updated offline, which decides when it needs updates (`need_update`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub enum ObjectScheduleKind {
  /// Updated while offline, alive and directly controlled, as a stalker or a monster.
  #[state(tag = 0)]
  Creature,
  /// Updated while offline and directly controlled, as a smart terrain.
  #[state(tag = 1)]
  SmartTerrain,
  /// Updated while offline, in place of its members, as a squad.
  #[state(tag = 2)]
  Group,
}
