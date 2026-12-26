use serde::Serialize;
use xrf_game_contract::Difficulty;

use crate::definition::holder_dispersion_factors::HolderDispersionFactors;
use crate::definition::weapon_bullet::WeaponBullet;
use crate::definition::weapon_dispersion_definition::WeaponDispersionDefinition;

/// How a firearm's bullets fly and hit, `CShootingObject::LoadFireParams` and `CWeapon::Load`: its base dispersion and
/// how wear widens it, its hit power by difficulty, impulse, range and bullet speed, the crosshair's ease, the factor
/// on its rounds' piercing, the chance one meeting the player hits it, and how it scales its holder's dispersion.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponBallistics {
  /// Radians.
  pub dispersion_base: f32,
  /// How many times the base is added fully worn.
  pub dispersion_condition_factor: f32,
  /// Hit power for the novice, stalker, veteran and master.
  pub hit_powers: [f32; 4],
  /// The push a hit gives.
  pub hit_impulse: f32,
  /// Metres a bullet flies at most.
  pub fire_distance: f32,
  /// Metres a second.
  pub bullet_speed: f32,
  /// Seconds a whole radian of the holder's dispersion takes to ease in.
  pub crosshair_inertion: f32,
  /// On its rounds' armour piercing.
  pub armor_piercing_factor: f32,
  /// Chance, from 0 to 1, that a round meeting the player from afar hits it, at every difficulty.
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
  /// `CFireDispertionController::default_inertion`.
  pub const DEFAULT_CROSSHAIR_INERTION: f32 = 5.91;

  /// How the bullets of a weapon defined by `bullet` and `dispersion` fly.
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

  /// The hit power `difficulty` fires with.
  pub fn get_hit_power(&self, difficulty: Difficulty) -> f32 {
    self.hit_powers[difficulty.get_index()]
  }
}
