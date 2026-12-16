use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::perception::creature_perception_config::CreaturePerceptionConfig;

/// How much each creature section of a tree remembers, read once at a new game.
#[derive(Debug, Default)]
pub struct PerceptionConfigs {
  creatures: HashMap<String, CreaturePerceptionConfig>,
}

impl PerceptionConfigs {
  /// Reads every section of `system` naming how much it remembers; any other remembers X-Ray's defaults. Mistyped
  /// counts are counted at info level and listed at debug.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut creatures: HashMap<String, CreaturePerceptionConfig> = HashMap::new();

    for name in system.get_section_names() {
      if let Some(mut section) = system
        .read_section(name, &mut issues)
        .filter(|section| section.has(CreaturePerceptionConfig::HITS_KEY))
      {
        creatures.insert(String::from(name), CreaturePerceptionConfig::read(&mut section));
      }
    }

    log::info!(
      "Perception: {} creature sections name how much they remember, {} issues, listed at debug level",
      creatures.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Perception config: {issue}");
    }

    Self { creatures }
  }

  /// Returns how much creature section `section` remembers.
  pub(crate) fn get(&self, section: &str) -> CreaturePerceptionConfig {
    self.creatures.get(section).copied().unwrap_or_default()
  }
}
