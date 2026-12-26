use serde::Serialize;
use xrf_game_config::ConfigReader;

/// Collide sound volumes the tree sets (`[sound]` in `system.ltx`), which a hard landing's impact plays between.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MaterialSoundsConfig {
  /// Volume at the least impact (`snd_collide_min_volume`).
  pub collide_min_volume: f32,
  /// Volume X-Ray's impact scale reaches at its greatest (`snd_collide_max_volume`).
  pub collide_max_volume: f32,
}

impl Default for MaterialSoundsConfig {
  /// The volumes a missing or invalid key keeps.
  fn default() -> Self {
    Self {
      collide_min_volume: 0.1,
      collide_max_volume: 200.0,
    }
  }
}

impl MaterialSoundsConfig {
  /// Section holding the volumes.
  pub const SECTION: &'static str = "sound";

  /// Reads the volumes from `section`; missing or invalid keys are issues and keep the defaults, as X-Ray reads
  /// both unconditioned (`PhysicsGamePars.cpp`).
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      collide_min_volume: section.require_or("snd_collide_min_volume", defaults.collide_min_volume),
      collide_max_volume: section.require_or("snd_collide_max_volume", defaults.collide_max_volume),
    }
  }
}
