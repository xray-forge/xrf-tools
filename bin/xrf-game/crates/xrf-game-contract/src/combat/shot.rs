use xrf_game_objects::{EntityName, ObjectId};

use crate::combat::shot_aim::ShotAim;

/// Round leaving a barrel, as `CWeapon::FireTrace` passes it to `CShootingObject::FireBullet`.
///
/// The speed, power, impulse, range and piercing are those of each pellet, with the round's factors applied.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
  pub weapon: ObjectId,
  /// Creature holding the weapon, the owner of the hits.
  pub shooter: ObjectId,
  /// Entity of the round's box.
  pub ammo: EntityName,
  pub aim: ShotAim,
  /// Dispersion that each pellet draws from, in radians.
  pub dispersion: f32,
  /// Speed in metres a second.
  pub speed: f32,
  pub power: f32,
  pub impulse: f32,
  /// Range in metres.
  pub range: f32,
  pub armor_piercing: f32,
  /// Weapon's chance from 0 to 1 that a pellet hits the player from far away. It applies to the player alone, whoever
  /// fires.
  pub hit_probability: f32,
  pub pellets: u32,
  pub is_ricochet_allowed: bool,
}
