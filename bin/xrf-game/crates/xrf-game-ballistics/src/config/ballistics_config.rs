use serde::Serialize;
use xrf_game_config::ConfigReader;
use xrf_math::glam::Vec3;

/// Flight settings of every bullet from `[bullet_manager]` (`CBulletManager::Load`).
///
/// Single player uses the global air resistance, never the round's own.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BallisticsConfig {
  /// Downward acceleration in m/s² (`gravity_const`).
  pub gravity: f32,
  /// Share of the start velocity lost each second, until the bullet only falls (`air_resistance_k`).
  pub air_resistance: f32,
  /// Share of its speed a ricochet loses on a head-on hit, less at a shallow angle (`collision_energy_min`).
  pub collision_energy_min: f32,
  /// Largest share of its speed a ricochet keeps (`collision_energy_max`).
  pub collision_energy_max: f32,
  /// Metres of flight over which the chance to hit the player falls from 1 to the weapon's
  /// (`hit_probability_max_dist`).
  pub hit_probability_distance: f32,
}

impl Default for BallisticsConfig {
  /// Returns the values a missing or invalid key keeps.
  fn default() -> Self {
    Self {
      gravity: 9.81,
      air_resistance: 1.0,
      collision_energy_min: 0.8,
      collision_energy_max: 0.5,
      hit_probability_distance: 3.0,
    }
  }
}

impl BallisticsConfig {
  /// Config section of the values.
  pub const SECTION: &'static str = "bullet_manager";

  /// Reads the values from `section`. Missing or invalid keys are issues and keep the defaults.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      gravity: section.require_or("gravity_const", defaults.gravity),
      air_resistance: section.require_or("air_resistance_k", defaults.air_resistance),
      collision_energy_min: section.require_or("collision_energy_min", defaults.collision_energy_min),
      collision_energy_max: section.require_or("collision_energy_max", defaults.collision_energy_max),
      hit_probability_distance: section.require_or("hit_probability_max_dist", defaults.hit_probability_distance),
    }
  }

  /// Returns gravity as a vector.
  pub fn get_gravity(&self) -> Vec3 {
    Vec3::new(0.0, -self.gravity, 0.0)
  }
}
