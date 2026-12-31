use xrf_game_definition::Definition;

use crate::definition::hud_motion_definition::HudMotionDefinition;
use crate::definition::weapon_hud_motion::WeaponHudMotion;
use crate::hud::weapon_action::WeaponAction;

/// Motions of the hands and a weapon. Each is played where the weapon has that action.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct WeaponHudMotionsDefinition {
  /// Drawing the weapon.
  pub draw: Option<HudMotionDefinition>,
  /// Putting the weapon away.
  pub holster: Option<HudMotionDefinition>,
  /// Holding the weapon still.
  pub idle: Option<HudMotionDefinition>,
  /// Holding the weapon at the eye.
  pub aim: Option<HudMotionDefinition>,
  /// Raising the weapon to the eye. Without this motion it is raised at once.
  pub aim_start: Option<HudMotionDefinition>,
  /// Lowering the weapon from the eye. Without this motion it is lowered at once.
  pub aim_end: Option<HudMotionDefinition>,
  /// Firing.
  pub shot: Option<HudMotionDefinition>,
  /// Firing while aiming. Defaults to `shot`.
  pub shot_aimed: Option<HudMotionDefinition>,
  /// Reloading.
  pub reload: Option<HudMotionDefinition>,
  /// Reloading when only one round goes in, as into one of two barrels. Defaults to `reload`.
  pub reload_one: Option<HudMotionDefinition>,
  /// Clearing a jam. Without this motion a jam takes a whole reload.
  pub reload_jammed: Option<HudMotionDefinition>,
  /// Switching the fire mode. Without this motion it is switched at once.
  pub switch_mode: Option<HudMotionDefinition>,
  /// Opening a weapon that loads one round at a time.
  pub open: Option<HudMotionDefinition>,
  /// Loading one round of a weapon that loads one at a time.
  pub add_cartridge: Option<HudMotionDefinition>,
  /// Closing a weapon that loads one round at a time.
  pub close: Option<HudMotionDefinition>,
  /// Switching to the attack that the hud is for, from the weapon's other one. Without this motion it is switched at
  /// once.
  pub switch_attack: Option<HudMotionDefinition>,
  /// Readying a weapon for its throw. Without this motion it is ready at once.
  pub throw_start: Option<HudMotionDefinition>,
  /// Holding a throw back.
  pub throw_hold: Option<HudMotionDefinition>,
  /// Throwing the weapon, which leaves the hand at the first mark after the start of the motion, else at its end.
  /// Without this motion it leaves at once.
  pub throw: Option<HudMotionDefinition>,
  /// Striking with the weapon, which lands at the first mark after the start of the motion, else at its end. Without
  /// this motion it lands at once.
  pub strike: Option<HudMotionDefinition>,
  /// Drawing the weapon back after a strike.
  pub strike_end: Option<HudMotionDefinition>,
  /// Striking with the weapon's second attack, which lands as `strike` does.
  pub secondary_strike: Option<HudMotionDefinition>,
  /// Drawing the weapon back after a strike of its second attack.
  pub secondary_strike_end: Option<HudMotionDefinition>,
}

impl WeaponHudMotionsDefinition {
  /// Returns every motion given, with its action.
  pub(crate) fn list_given(&self) -> impl Iterator<Item = WeaponHudMotion<'_>> {
    [
      (WeaponAction::Draw, &self.draw),
      (WeaponAction::Holster, &self.holster),
      (WeaponAction::Idle, &self.idle),
      (WeaponAction::Aim, &self.aim),
      (WeaponAction::AimStart, &self.aim_start),
      (WeaponAction::AimEnd, &self.aim_end),
      (WeaponAction::Shot, &self.shot),
      (WeaponAction::ShotAimed, &self.shot_aimed),
      (WeaponAction::Reload, &self.reload),
      (WeaponAction::ReloadOne, &self.reload_one),
      (WeaponAction::ReloadJammed, &self.reload_jammed),
      (WeaponAction::SwitchMode, &self.switch_mode),
      (WeaponAction::Open, &self.open),
      (WeaponAction::AddCartridge, &self.add_cartridge),
      (WeaponAction::Close, &self.close),
      (WeaponAction::SwitchAttack, &self.switch_attack),
      (WeaponAction::ThrowStart, &self.throw_start),
      (WeaponAction::ThrowHold, &self.throw_hold),
      (WeaponAction::Throw, &self.throw),
      (WeaponAction::Strike, &self.strike),
      (WeaponAction::StrikeEnd, &self.strike_end),
      (WeaponAction::SecondaryStrike, &self.secondary_strike),
      (WeaponAction::SecondaryStrikeEnd, &self.secondary_strike_end),
    ]
    .into_iter()
    .filter_map(|(action, motion)| motion.as_ref().map(|motion| WeaponHudMotion { action, motion }))
  }
}
