use xrf_game_serialization::StateSerialize;

/// Online and offline switching of an object, as `CSE_ALifeObject::can_switch_online` and `can_switch_offline` decide
/// it. Dead creatures and empty ammo boxes also stay online, by `ObjectRegistry::may_go_offline`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub enum ObjectSwitching {
  /// Online near the player, offline far away.
  #[default]
  #[state(tag = 0)]
  ByDistance,
  /// Always online, however far the player is.
  #[state(tag = 1)]
  AlwaysOnline,
  /// Always offline.
  #[state(tag = 2)]
  AlwaysOffline,
  /// Online while its members are, as a squad.
  #[state(tag = 3)]
  Group,
  /// Never switches, as a graph point.
  #[state(tag = 4)]
  Never,
}
