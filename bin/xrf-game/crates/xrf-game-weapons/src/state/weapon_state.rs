use xrf_game_objects::{StateDigest, StateHasher};

/// What a drawn firearm is doing, `CHudItem` and `CWeapon`'s states; a hidden one is no longer drawn. A motion may end
/// as a state other than the weapon's own: the fire mode switch plays in idle and ends as `SwitchMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponState {
  /// Drawn into the hands (`eShowing`).
  Showing,
  Idle,
  /// Firing a queue (`eFire`).
  Fire,
  /// Loading the magazine, or a shotgun's tube a cartridge at a time (`eReload`).
  Reload,
  /// Put away (`eHiding`); hidden at the motion's end.
  Hiding,
  /// The fire mode switch's motion, which ends by turning the mode (`eSwitchMode`).
  SwitchMode,
  /// Raised to the sights and lowered (`eAimStart`, `eAimEnd`).
  AimStart,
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

  fn get_number(self) -> u8 {
    match self {
      Self::Showing => 0,
      Self::Idle => 1,
      Self::Fire => 2,
      Self::Reload => 3,
      Self::Hiding => 4,
      Self::SwitchMode => 5,
      Self::AimStart => 6,
      Self::AimEnd => 7,
    }
  }
}

impl StateDigest for WeaponState {
  fn digest(&self, hasher: &mut StateHasher) {
    self.get_number().digest(hasher);
  }
}
