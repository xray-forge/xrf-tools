use xrf_game_objects::ObjectId;

use crate::combat::shot_aim::ShotAim;

/// A round leaving a barrel, as `CWeapon::FireTrace` hands it to `CShootingObject::FireBullet`: the weapon and the
/// creature firing it, where from and toward, the dispersion each of its pellets draws from, the speed, power, impulse,
/// range and piercing of each, the round's factors applied, and the chance one meeting the player far off hits it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
  pub weapon: ObjectId,
  /// The creature holding the weapon, whose hits its bullets' are.
  pub shooter: ObjectId,
  /// The round's ammo section.
  pub ammo: String,
  pub aim: ShotAim,
  /// Radians.
  pub dispersion: f32,
  /// Metres a second.
  pub speed: f32,
  pub power: f32,
  pub impulse: f32,
  /// Metres.
  pub range: f32,
  pub armor_piercing: f32,
  /// From 0 to 1, the weapon's: whoever fires, it bears on the player alone.
  pub hit_probability: f32,
  pub pellets: u32,
  pub is_ricochet_allowed: bool,
}
