use serde::Serialize;
use xrf_game_config::ConfigReader;

/// Volumes that scale the collide sound of a hard landing, from `[sound]` in `system.ltx`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MaterialSoundsConfig {
  /// Volume at the least impact (`snd_collide_min_volume`).
  pub collide_min_volume: f32,
  /// Volume at the greatest impact on X-Ray's scale (`snd_collide_max_volume`).
  pub collide_max_volume: f32,
}

impl Default for MaterialSoundsConfig {
  /// Returns the volumes used for a missing or invalid key.
  fn default() -> Self {
    Self {
      collide_min_volume: 0.1,
      collide_max_volume: 200.0,
    }
  }
}

impl MaterialSoundsConfig {
  /// Section with the volumes.
  pub const SECTION: &'static str = "sound";

  /// Reads the volumes from `section`. A missing or invalid key is an issue and takes its default, as X-Ray always
  /// reads both (`PhysicsGamePars.cpp`).
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      collide_min_volume: section.require_or("snd_collide_min_volume", defaults.collide_min_volume),
      collide_max_volume: section.require_or("snd_collide_max_volume", defaults.collide_max_volume),
    }
  }
}
