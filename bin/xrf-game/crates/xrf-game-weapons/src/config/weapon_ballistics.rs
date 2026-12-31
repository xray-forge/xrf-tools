use serde::Serialize;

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
  /// Hit power, before the factors of the round and of the holder.
  pub hit_power: f32,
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
  /// Chance, from 0 to 1, that a round meeting the player from afar hits.
  pub hit_probability: f32,
  pub holder_factors: HolderDispersionFactors,
}

impl Default for WeaponBallistics {
  fn default() -> Self {
    Self {
      dispersion_base: 0.0,
      dispersion_condition_factor: 0.0,
      hit_power: 0.0,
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

  /// Creates the ballistics of a weapon from its bullet and dispersion definitions. One without bullets has zeros for
  /// them, and one without a dispersion adds none to its holder's.
  pub fn of_definition(bullet: Option<&WeaponBullet>, dispersion: Option<&WeaponDispersionDefinition>) -> Self {
    let ballistics: Self = dispersion.map_or_else(Self::default, |dispersion| Self {
      dispersion_base: dispersion.base.to_radians(),
      dispersion_condition_factor: dispersion.worn_factor,
      crosshair_inertion: dispersion.crosshair_time,
      holder_factors: dispersion.holder.clone(),
      ..Self::default()
    });

    match bullet {
      Some(bullet) => Self {
        hit_power: bullet.hit_power,
        hit_impulse: bullet.impulse,
        fire_distance: bullet.distance,
        bullet_speed: bullet.speed,
        armor_piercing_factor: bullet.armor_piercing_factor,
        hit_probability: bullet.hit_probability,
        ..ballistics
      },
      None => ballistics,
    }
  }
}
