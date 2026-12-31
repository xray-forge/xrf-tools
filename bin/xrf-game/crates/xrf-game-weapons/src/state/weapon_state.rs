use xrf_game_serialization::StateSerialize;

/// State of a drawn firearm, as in X-Ray's `CHudItem` and `CWeapon`. A hidden firearm is no longer drawn.
///
/// A motion may end as another state than the weapon's current one. The fire mode switch plays in idle and ends as
/// `SwitchMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub enum WeaponState {
  /// Being drawn (`eShowing`).
  #[state(tag = 0)]
  Showing,
  #[state(tag = 1)]
  Idle,
  /// Firing the shots of a pull (`eFire`).
  #[state(tag = 2)]
  Fire,
  /// Loading the magazine, or a tube one cartridge at a time (`eReload`).
  #[state(tag = 3)]
  Reload,
  /// Being put away (`eHiding`). The weapon is hidden at the end of the motion.
  #[state(tag = 4)]
  Hiding,
  /// Switching the fire mode, which changes at the end of the motion (`eSwitchMode`).
  #[state(tag = 5)]
  SwitchMode,
  /// Raising to the sights, or lowering for `AimEnd` (`eAimStart`, `eAimEnd`).
  #[state(tag = 6)]
  AimStart,
  #[state(tag = 7)]
  AimEnd,
  /// Switching to the weapon's second attack, or back to its own (`eSwitch`). It plays in idle too.
  #[state(tag = 8)]
  SwitchAttack,
}

impl WeaponState {
  /// Returns the name of the state for the console and the game's reads.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Showing => "showing",
      Self::Idle => "idle",
      Self::Fire => "fire",
      Self::Reload => "reload",
      Self::Hiding => "hiding",
      Self::SwitchMode => "switch_mode",
      Self::AimStart => "aim_start",
      Self::AimEnd => "aim_end",
      Self::SwitchAttack => "switch_attack",
    }
  }
}
