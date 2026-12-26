use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::blast::blast_config::BlastConfig;

/// Blast of every exploding section of a tree, read once at a new game: grenades, rockets, barrels and gas tanks.
#[derive(Debug, Default, Serialize)]
#[serde(transparent)]
pub struct BlastConfigs {
  sections: HashMap<String, BlastConfig>,
}

impl BlastConfigs {
  /// Reads every section of `system` with a blast radius. Mistyped and missing keys are counted at info level and
  /// listed at debug.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let sections: HashMap<String, BlastConfig> = system
      .get_section_names()
      .filter_map(|name| {
        Some((
          String::from(name),
          BlastConfig::read(&mut system.read_section(name, &mut issues)?)?,
        ))
      })
      .collect();

    log::info!(
      "Blasts: {} sections explode, {} issues, listed at debug level",
      sections.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Blast config: {issue}");
    }

    Self { sections }
  }

  /// Returns the blast of `section`, or `None` for one that does not explode.
  pub fn get(&self, section: &str) -> Option<&BlastConfig> {
    self.sections.get(section)
  }
}
