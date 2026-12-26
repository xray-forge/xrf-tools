use std::time::Duration;

use serde::Serialize;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

/// Body release's rules from `managers\release_body_manager.ltx`'s `[config]`, as xrf-engine's `DeathConfig` reads
/// them: how many corpses lie at once, how long one lies before it may go, and how near the player none goes. A missing
/// key keeps xrf-engine's default.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct BodyReleaseConfig {
  /// Metres from the player within which no corpse is released (`min_distance`).
  pub min_distance: f32,
  /// How long a corpse lies before it may be released (`idle_after_death`, in milliseconds).
  pub idle_after_death: Duration,
  /// Corpses lying at once before the farthest go (`max_body_count`).
  pub max_bodies: usize,
}

impl Default for BodyReleaseConfig {
  /// xrf-engine's defaults: 70 m, a minute and 15 corpses.
  fn default() -> Self {
    Self {
      min_distance: 70.0,
      idle_after_death: Duration::from_secs(60),
      max_bodies: 15,
    }
  }
}

impl BodyReleaseConfig {
  /// The config's path under `configs`.
  pub const FILE: &'static str = "managers\\release_body_manager.ltx";

  const SECTION: &'static str = "config";

  /// Reads `file`'s `[config]`, each mistyped key an issue in `issues` keeping its default; a file without the section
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
