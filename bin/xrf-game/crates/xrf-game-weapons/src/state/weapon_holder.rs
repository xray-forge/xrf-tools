use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::state::weapon_dispersion::WeaponDispersion;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::system::weapon_shooter::WeaponShooter;

/// Creature that holds firearms: its drawn firearm, dispersion, view direction, recoil and movement. The player is one
/// holder among others.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct WeaponHolder {
  /// Drawn firearm. `None` for empty hands, for another item in hand, and between the hide of one weapon and the show
  /// of the next.
  pub hand: Option<WeaponHand>,
  /// Crosshair's eased dispersion and the holder's own share, in radians.
  pub dispersion: WeaponDispersion,
  /// View direction at the last step, from which the turning of the view is measured.
  pub view: Vec3,
  /// Camera recoil while it climbs or relaxes. Only a holder with its own view has one.
  pub recoil: Option<WeaponRecoil>,
  /// Movement and aim of this step, from the holder's controller and body.
  pub shooter: WeaponShooter,
}

impl Default for WeaponHolder {
  /// Creates a holder with empty hands at the origin, looking along `+z`.
  fn default() -> Self {
    let shooter: WeaponShooter = WeaponShooter::default();

    Self {
      hand: None,
      dispersion: WeaponDispersion::default(),
      view: shooter.aim.direction,
      recoil: None,
      shooter,
    }
  }
}
