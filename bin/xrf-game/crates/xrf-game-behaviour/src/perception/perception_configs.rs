use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::perception::creature_perception_config::CreaturePerceptionConfig;

/// What each creature section of a tree remembers and hears, read once at a new game.
#[derive(Debug, Default, Serialize)]
pub struct PerceptionConfigs {
  creatures: HashMap<String, CreaturePerceptionConfig>,
  /// What a section naming nothing of perception remembers and hears.
  fallback: CreaturePerceptionConfig,
}

impl PerceptionConfigs {
  /// Reads every section of `system` naming how much it remembers or how it hears; any other keeps the defaults.
  /// Mistyped and missing keys are counted at info level and listed at debug.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let creatures: HashMap<String, CreaturePerceptionConfig> = system
      .get_section_names()
      .filter_map(|name| {
        Some((
          String::from(name),
          CreaturePerceptionConfig::read(system, name, &mut issues)?,
        ))
      })
      .collect();

    log::info!(
      "Perception: {} creature sections name what they remember or hear, {} issues, listed at debug level",
      creatures.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Perception config: {issue}");
    }

    Self {
      creatures,
      fallback: CreaturePerceptionConfig::default(),
    }
  }

  /// Returns what creature section `section` remembers and hears.
  pub(crate) fn get(&self, section: &str) -> &CreaturePerceptionConfig {
    self.creatures.get(section).unwrap_or(&self.fallback)
  }
}
