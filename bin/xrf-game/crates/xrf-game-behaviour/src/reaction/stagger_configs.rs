use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_loop::LoopTime;

use crate::reaction::stagger::Stagger;
use crate::reaction::stagger_config::StaggerConfig;

/// How each creature section of a tree staggers, read once at a new game.
#[derive(Debug, Default, Serialize)]
#[serde(transparent)]
pub struct StaggerConfigs {
  sections: HashMap<String, StaggerConfig>,
}

impl StaggerConfigs {
  /// Reads every section of `system` hits can stagger. Mistyped and missing keys are counted at info level and listed
  /// at debug.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let sections: HashMap<String, StaggerConfig> = system
      .get_section_names()
      .filter_map(|name| Some((String::from(name), StaggerConfig::read(system, name, &mut issues)?)))
      .collect();

    log::info!(
      "Staggers: {} creature sections stagger, {} issues, listed at debug level",
      sections.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Stagger config: {issue}");
    }

    Self { sections }
  }

  /// Returns how creatures of `section` stagger; `None` for one hits never stagger.
  pub(crate) fn get(&self, section: &str) -> Option<&StaggerConfig> {
    self.sections.get(section)
  }

  /// Returns the power of hits that has creatures of `section` stagger; `None` for one hits never stagger.
  pub fn find_threshold(&self, section: &str) -> Option<f32> {
    self.get(section).map(|config| config.threshold)
  }

  /// Returns the power of the hits that wear a creature of `section` down as `stagger` at `time`; `None` for one hits
  /// never stagger.
  pub fn find_worn(&self, section: &str, stagger: &Stagger, time: &LoopTime) -> Option<f32> {
    self.get(section).map(|config| stagger.find_worn(time, config.recovery))
  }
}
