use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::monster::monster_attack_config::MonsterAttackConfig;

/// How each monster section of a tree attacks, read once at a new game.
#[derive(Debug, Default, Serialize)]
#[serde(transparent)]
pub struct MonsterAttackConfigs {
  sections: HashMap<String, MonsterAttackConfig>,
}

impl MonsterAttackConfigs {
  /// Reads every section of `system` naming its strikes. Mistyped and missing keys are counted at info level and listed
  /// at debug.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let sections: HashMap<String, MonsterAttackConfig> = system
      .get_section_names()
      .filter_map(|name| {
        Some((
          String::from(name),
          MonsterAttackConfig::read(system, name, &mut issues)?,
        ))
      })
      .collect();

    log::info!(
      "Attacks: {} monster sections strike, {} of them leap, {} issues, listed at debug level",
      sections.len(),
      sections.values().filter(|config| config.jump.is_some()).count(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Attack config: {issue}");
    }

    Self { sections }
  }

  /// Whether creatures of `section` attack as monsters, with their bodies.
  pub fn contains(&self, section: &str) -> bool {
    self.sections.contains_key(section)
  }

  /// Returns how creatures of `section` attack; `None` for one that is no monster.
  pub(crate) fn get(&self, section: &str) -> Option<&MonsterAttackConfig> {
    self.sections.get(section)
  }
}
