use std::time::Duration;

use serde::Serialize;
use xrf_game_config::ConfigReader;

/// Settings of A-Life from `[alife]` (`gamedata/configs/alife.ltx`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct AlifeSettings {
  /// Middle of the online and offline switch distances from the actor, in metres (`switch_distance`).
  pub switch_distance: f32,
  /// Margin of the online and offline distances around it, as a share of it (`switch_factor`).
  pub switch_factor: f32,
  /// Offline objects updated at each update (`objects_per_update`).
  pub objects_per_update: u32,
  /// Bounds of the scheduler for the A-Life update, in milliseconds (`schedule_min`, `schedule_max`).
  pub schedule_min: u32,
  pub schedule_max: u32,
}

impl Default for AlifeSettings {
  /// Returns Call of Pripyat's values (`gamedata/configs/alife.ltx`).
  fn default() -> Self {
    Self {
      switch_distance: 150.0,
      switch_factor: 0.1,
      objects_per_update: 10,
      schedule_min: 1,
      schedule_max: 1,
    }
  }
}

impl AlifeSettings {
  /// Name of the config section.
  pub const SECTION: &'static str = "alife";

  /// Weight of the interval between the scheduler's bounds (`CALifeUpdateManager::shedule_Scale`).
  const SCHEDULE_SCALE: f32 = 0.5;

  /// Reads `[alife]`. A missing or invalid key is an issue and takes Call of Pripyat's value.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      switch_distance: section.require_or("switch_distance", defaults.switch_distance),
      switch_factor: section.require_or("switch_factor", defaults.switch_factor),
      objects_per_update: section.require_or("objects_per_update", defaults.objects_per_update),
      schedule_min: section.require_or("schedule_min", defaults.schedule_min),
      schedule_max: section.require_or("schedule_max", defaults.schedule_max),
    }
  }

  /// Returns the distance in metres within which offline objects go online (`CALifeSwitchManager::online_distance`).
  pub fn get_online_distance(&self) -> f32 {
    self.switch_distance * (1.0 - self.switch_factor)
  }

  /// Returns the distance in metres beyond which online objects go offline (`CALifeSwitchManager::offline_distance`).
  pub fn get_offline_distance(&self) -> f32 {
    self.switch_distance * (1.0 + self.switch_factor)
  }

  /// Returns the update interval as X-Ray's scheduler computes it (`CSheduler::ProcessStep`): at least 30 ms, and 265
  /// ms in Call of Pripyat.
  pub fn get_update_interval(&self) -> Duration {
    let lowest: u32 = self.schedule_min.max(30);
    let highest: u32 = 1000_u32.midpoint(self.schedule_max);
    let weighed: u32 = lowest + ((highest.saturating_sub(lowest)) as f32 * Self::SCHEDULE_SCALE).floor() as u32;

    Duration::from_millis(u64::from(weighed.clamp(lowest.max(20), highest.max(lowest))))
  }
}
