use serde::Serialize;
use xrf_game_serialization::StateSerialize;

/// Action of a drawn weapon that the hands show by a motion.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, StateSerialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponAction {
  #[state(tag = 0)]
  Draw,
  #[state(tag = 1)]
  Holster,
  /// Holding the weapon still.
  #[state(tag = 2)]
  Idle,
  /// Holding the weapon at the eye.
  #[state(tag = 3)]
  Aim,
  /// Raising the weapon to the eye.
  #[state(tag = 4)]
  AimStart,
  /// Lowering the weapon from the eye.
  #[state(tag = 5)]
  AimEnd,
  #[state(tag = 6)]
  Shot,
  #[state(tag = 7)]
  ShotAimed,
  #[state(tag = 8)]
  Reload,
  /// Reloading when only one round goes in.
  #[state(tag = 9)]
  ReloadOne,
  /// Clearing a jam.
  #[state(tag = 10)]
  ReloadJammed,
  /// Switching the fire mode.
  #[state(tag = 11)]
  SwitchMode,
  /// Opening a weapon that loads one round at a time.
  #[state(tag = 12)]
  Open,
  /// Loading one round of a weapon that loads one at a time.
  #[state(tag = 13)]
  AddCartridge,
  /// Closing a weapon that loads one round at a time.
  #[state(tag = 14)]
  Close,
  /// Switching to the attack that the hud is for.
  #[state(tag = 15)]
  SwitchAttack,
  /// Readying the weapon for a throw.
  #[state(tag = 16)]
  ThrowStart,
  /// Holding the throw back.
  #[state(tag = 17)]
  ThrowHold,
  /// Throwing the weapon.
  #[state(tag = 18)]
  Throw,
  /// Striking with the weapon.
  #[state(tag = 19)]
  Strike,
  /// Drawing the weapon back after a strike.
  #[state(tag = 20)]
  StrikeEnd,
  /// Striking with the weapon's second attack.
  #[state(tag = 21)]
  SecondaryStrike,
  /// Drawing the weapon back after a strike of its second attack.
  #[state(tag = 22)]
  SecondaryStrikeEnd,
}

impl WeaponAction {
  /// Returns the name of the action, which is its field in a hud's motions.
  pub const fn get_name(self) -> &'static str {
    match self {
      Self::Draw => "draw",
      Self::Holster => "holster",
      Self::Idle => "idle",
      Self::Aim => "aim",
      Self::AimStart => "aim_start",
      Self::AimEnd => "aim_end",
      Self::Shot => "shot",
      Self::ShotAimed => "shot_aimed",
      Self::Reload => "reload",
      Self::ReloadOne => "reload_one",
      Self::ReloadJammed => "reload_jammed",
      Self::SwitchMode => "switch_mode",
      Self::Open => "open",
      Self::AddCartridge => "add_cartridge",
      Self::Close => "close",
      Self::SwitchAttack => "switch_attack",
      Self::ThrowStart => "throw_start",
      Self::ThrowHold => "throw_hold",
      Self::Throw => "throw",
      Self::Strike => "strike",
      Self::StrikeEnd => "strike_end",
      Self::SecondaryStrike => "secondary_strike",
      Self::SecondaryStrikeEnd => "secondary_strike_end",
    }
  }
}
