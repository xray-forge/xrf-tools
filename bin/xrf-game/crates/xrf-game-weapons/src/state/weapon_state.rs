use xrf_game_objects::Archived;

/// What a drawn firearm is doing, `CHudItem` and `CWeapon`'s states; a hidden one is no longer drawn. A motion may end
/// as a state other than the weapon's own: the fire mode switch plays in idle and ends as `SwitchMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum WeaponState {
  /// Drawn into the hands (`eShowing`).
  #[archived(tag = 0)]
  Showing,
  #[archived(tag = 1)]
  Idle,
  /// Firing a queue (`eFire`).
  #[archived(tag = 2)]
  Fire,
  /// Loading the magazine, or a shotgun's tube a cartridge at a time (`eReload`).
  #[archived(tag = 3)]
  Reload,
  /// Put away (`eHiding`); hidden at the motion's end.
  #[archived(tag = 4)]
  Hiding,
  /// The fire mode switch's motion, which ends by turning the mode (`eSwitchMode`).
  #[archived(tag = 5)]
  SwitchMode,
  /// Raised to the sights and lowered (`eAimStart`, `eAimEnd`).
  #[archived(tag = 6)]
  AimStart,
  #[archived(tag = 7)]
  AimEnd,
}

impl WeaponState {
  /// The state's name as readers and the console print it.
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
