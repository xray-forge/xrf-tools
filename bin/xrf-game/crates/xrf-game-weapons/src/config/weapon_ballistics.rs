use serde::Serialize;
use xrf_game_contract::Difficulty;

use crate::definition::holder_dispersion_factors::HolderDispersionFactors;
use crate::definition::weapon_bullet::WeaponBullet;
use crate::definition::weapon_dispersion_definition::WeaponDispersionDefinition;

/// Flight, hit and dispersion values of a firearm's bullets, as X-Ray's `CShootingObject::LoadFireParams` and
/// `CWeapon::Load` read them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponBallistics {
  /// Base dispersion, in radians.
  pub dispersion_base: f32,
  /// Multiple of the base added at full wear.
  pub dispersion_condition_factor: f32,
  /// Hit power for the novice, stalker, veteran and master difficulties.
  pub hit_powers: [f32; 4],
  /// Impulse of a hit.
  pub hit_impulse: f32,
  /// Greatest flight distance of a bullet, in metres.
  pub fire_distance: f32,
  /// Bullet speed, in metres a second.
  pub bullet_speed: f32,
  /// Seconds the crosshair takes to ease through one radian of the holder's dispersion.
  pub crosshair_inertion: f32,
  /// Factor on the armour piercing of the rounds.
  pub armor_piercing_factor: f32,
  /// Chance, from 0 to 1, that a round meeting the player from afar hits, at every difficulty.
  pub hit_probability: f32,
  pub holder_factors: HolderDispersionFactors,
}

impl Default for WeaponBallistics {
  fn default() -> Self {
    Self {
      dispersion_base: 0.0,
      dispersion_condition_factor: 0.0,
      hit_powers: [0.0; 4],
      hit_impulse: 0.0,
      fire_distance: 0.0,
      bullet_speed: 0.0,
      crosshair_inertion: Self::DEFAULT_CROSSHAIR_INERTION,
      armor_piercing_factor: 1.0,
      hit_probability: 1.0,
      holder_factors: HolderDispersionFactors::default(),
    }
  }
}

impl WeaponBallistics {
  /// Default crosshair inertion, X-Ray's `CFireDispertionController::default_inertion`.
  pub const DEFAULT_CROSSHAIR_INERTION: f32 = 5.91;

  /// Creates the ballistics of a weapon from its bullet and dispersion definitions.
  pub fn of_definition(bullet: &WeaponBullet, dispersion: &WeaponDispersionDefinition) -> Self {
    let master: f32 = bullet.hit_power;

    Self {
      dispersion_base: dispersion.base.to_radians(),
      dispersion_condition_factor: dispersion.worn_factor,
      hit_powers: [
        bullet.novice_hit_power.unwrap_or(master),
        bullet.stalker_hit_power.unwrap_or(master),
        bullet.veteran_hit_power.unwrap_or(master),
        master,
      ],
      hit_impulse: bullet.impulse,
      fire_distance: bullet.distance,
      bullet_speed: bullet.speed,
      crosshair_inertion: dispersion.crosshair_time,
      armor_piercing_factor: bullet.armor_piercing_factor,
      hit_probability: bullet.hit_probability,
      holder_factors: dispersion.holder.clone(),
    }
  }

  /// Returns the hit power at `difficulty`.
  pub fn get_hit_power(&self, difficulty: Difficulty) -> f32 {
    self.hit_powers[difficulty.get_index()]
  }
}
