use std::time::Duration;

use serde::Serialize;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

/// Release rules from `[config]` of `managers\release_body_manager.ltx`, as xrf-engine's `DeathConfig` reads them. A
/// missing key keeps the default of xrf-engine.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BodyReleaseConfig {
  /// Distance from the player, in metres, within which no corpse is released (`min_distance`).
  pub min_distance: f32,
  /// Time a corpse lies before it may be released (`idle_after_death`, in milliseconds).
  #[serde(with = "xrf_units::duration_ms")]
  pub idle_after_death: Duration,
  /// Greatest number of corpses before the farthest are released (`max_body_count`).
  pub max_bodies: usize,
}

impl Default for BodyReleaseConfig {
  /// Creates the defaults of xrf-engine: 70 m, one minute and 15 corpses.
  fn default() -> Self {
    Self {
      min_distance: 70.0,
      idle_after_death: Duration::from_secs(60),
      max_bodies: 15,
    }
  }
}

impl BodyReleaseConfig {
  /// Path of the config under `configs`.
  pub const FILE: &'static str = "managers\\release_body_manager.ltx";

  const SECTION: &'static str = "config";

  /// Reads `[config]` of `file`. Each mistyped key adds an issue and keeps its default. A file without the section
  /// keeps every default.
  pub fn read(file: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let default: Self = Self::default();
    let Some(mut section): Option<ConfigReader<'_, '_>> = file.read_section(Self::SECTION, issues) else {
      return default;
    };

    Self {
      min_distance: section.read_or("min_distance", default.min_distance),
      idle_after_death: section
        .read::<u32>("idle_after_death")
        .map_or(default.idle_after_death, |millis| {
          Duration::from_millis(u64::from(millis))
        }),
      max_bodies: section
        .read::<u32>("max_body_count")
        .map_or(default.max_bodies, |count| count as usize),
    }
  }
}
