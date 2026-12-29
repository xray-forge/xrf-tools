use xrf_game_contract::Shot;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;
use crate::flight::bullet_density::BulletDensity;
use crate::flight::bullet_trajectory::BulletTrajectory;

/// Bullet in flight (`SBullet`).
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct Bullet {
  #[state(required)]
  pub weapon: ObjectId,
  #[state(required)]
  pub owner: ObjectId,
  /// Entity of the round's box.
  #[state(required)]
  pub ammo: EntityName,
  pub position: Vec3,
  /// Unit length.
  pub direction: Vec3,
  /// Metres a second.
  pub speed: f32,
  /// Speed at the muzzle, which scales the hit power.
  pub max_speed: f32,
  pub trajectory: BulletTrajectory,
  /// Seconds since the trajectory last started.
  pub life_time: f32,
  /// Metres flown.
  pub distance: f32,
  /// Range in metres.
  pub max_distance: f32,
  pub power: f32,
  pub impulse: f32,
  pub armor_piercing: f32,
  /// Chance from 0 to 1 to hit the player, reached after [`BallisticsConfig::hit_probability_distance`] of flight.
  #[state(default = "Bullet::certain_hit")]
  pub hit_probability: f32,
  /// Whether the bullet may still ricochet, once at most.
  pub is_ricochet_allowed: bool,
  /// Whether the bullet ricocheted on its last trace.
  pub has_ricocheted: bool,
  /// Material the bullet is inside, entered through a face's front.
  pub density: Option<BulletDensity>,
}

impl Bullet {
  /// Creates one pellet of `shot` leaving toward the unit vector `direction` (`SBullet::Init`).
  pub fn fire(shot: &Shot, direction: Vec3) -> Self {
    Self {
      weapon: shot.weapon,
      owner: shot.shooter,
      ammo: shot.ammo.clone(),
      position: shot.aim.origin,
      direction,
      speed: shot.speed,
      max_speed: shot.speed,
      trajectory: BulletTrajectory {
        start_position: shot.aim.origin,
        start_velocity: direction * shot.speed,
      },
      life_time: 0.0,
      distance: 0.0,
      max_distance: shot.range,
      power: shot.power,
      impulse: shot.impulse,
      armor_piercing: shot.armor_piercing,
      hit_probability: shot.hit_probability,
      is_ricochet_allowed: shot.is_ricochet_allowed,
      has_ricocheted: false,
      density: None,
    }
  }

  /// Returns the chance to hit the player `distance` metres ahead.
  ///
  /// The chance falls linearly from 1 at the muzzle to the weapon's over
  /// [`BallisticsConfig::hit_probability_distance`].
  pub(crate) fn get_hit_chance(&self, config: &BallisticsConfig, distance: f32) -> f32 {
    let share: f32 = ((self.distance + distance) / config.hit_probability_distance).min(1.0);

    1.0 + (self.hit_probability - 1.0) * share
  }

  /// Returns the chance of a bullet saved without one, which always hits.
  fn certain_hit() -> f32 {
    1.0
  }
}
