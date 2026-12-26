use serde::Serialize;
use xrf_game_config::ConfigReader;
use xrf_math::glam::Vec3;

/// What every bullet flies by, as the tree sets it (`[bullet_manager]`, `CBulletManager::Load`): single player flies
/// every bullet by the global air resistance, never the round's own.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BallisticsConfig {
  /// Metres a second squared pulling down (`gravity_const`).
  pub gravity: f32,
  /// Share of its start velocity a bullet loses a second, until it only falls (`air_resistance_k`).
  pub air_resistance: f32,
  /// How much of its speed a ricochet loses by how square it meets the face (`collision_energy_min`).
  pub collision_energy_min: f32,
  /// The most of its speed a ricochet keeps (`collision_energy_max`).
  pub collision_energy_max: f32,
  /// Metres of flight over which a bullet's chance to hit the player falls from certain to its weapon's
  /// (`hit_probability_max_dist`).
  pub hit_probability_distance: f32,
}

impl Default for BallisticsConfig {
  /// The values a missing or invalid key keeps.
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
  /// Section holding the values.
  pub const SECTION: &'static str = "bullet_manager";

  /// Reads the values from `section`; missing or invalid keys are issues and keep the defaults.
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

  /// The pull of gravity as a vector.
  pub fn get_gravity(&self) -> Vec3 {
    Vec3::new(0.0, -self.gravity, 0.0)
  }
}
