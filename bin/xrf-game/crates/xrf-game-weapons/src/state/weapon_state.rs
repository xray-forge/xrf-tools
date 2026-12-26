use xrf_game_archive::Archived;

/// State of a drawn firearm, as in X-Ray's `CHudItem` and `CWeapon`. A hidden firearm is no longer drawn.
///
/// A motion may end as another state than the weapon's current one. The fire mode switch plays in idle and ends as
/// `SwitchMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum WeaponState {
  /// Being drawn (`eShowing`).
  #[archived(tag = 0)]
  Showing,
  #[archived(tag = 1)]
  Idle,
  /// Firing the shots of a pull (`eFire`).
  #[archived(tag = 2)]
  Fire,
  /// Loading the magazine, or a shotgun's tube one cartridge at a time (`eReload`).
  #[archived(tag = 3)]
  Reload,
  /// Being put away (`eHiding`). The weapon is hidden at the end of the motion.
  #[archived(tag = 4)]
  Hiding,
  /// Switching the fire mode, which changes at the end of the motion (`eSwitchMode`).
  #[archived(tag = 5)]
  SwitchMode,
  /// Raising to the sights, or lowering for `AimEnd` (`eAimStart`, `eAimEnd`).
  #[archived(tag = 6)]
  AimStart,
  #[archived(tag = 7)]
  AimEnd,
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
    }
  }
}
