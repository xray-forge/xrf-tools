use xrf_game_serialization::StateSerialize;

/// State of a drawn weapon, as in X-Ray's `CHudItem`, `CWeapon` and `CMissile`. A hidden weapon is no longer drawn.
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
  /// Readying the weapon for a throw, as by pulling the pin of a grenade (`eThrowStart`).
  #[state(tag = 9)]
  ThrowStart,
  /// Holding back a throw, which gains speed (`eReady`).
  #[state(tag = 10)]
  ThrowHold,
  /// Throwing the weapon, which leaves the hand at the mark of the motion (`eThrow`).
  #[state(tag = 11)]
  Throw,
  /// Striking with the weapon, which lands at the mark or the end of the motion (`eFire`, `eFire2` of
  /// `CWeaponKnife`).
  #[state(tag = 12)]
  Strike,
  /// Drawing the weapon back after a strike.
  #[state(tag = 13)]
  StrikeEnd,
}

impl WeaponState {
  /// Returns whether the state lasts as long as its motion, and so is over at once without one.
  pub(crate) fn is_timed_by_motion(self) -> bool {
    matches!(
      self,
      Self::Showing | Self::Reload | Self::Hiding | Self::ThrowStart | Self::Throw | Self::Strike | Self::StrikeEnd
    )
  }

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
      Self::ThrowStart => "throw_start",
      Self::ThrowHold => "throw_hold",
      Self::Throw => "throw",
      Self::Strike => "strike",
      Self::StrikeEnd => "strike_end",
    }
  }
}
