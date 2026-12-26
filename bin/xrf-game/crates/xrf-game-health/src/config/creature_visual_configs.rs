use std::sync::Arc;

use xrf_collections::BTreeMap;

use crate::config::creature_visual_config::CreatureVisualConfig;

/// Configs of the visuals that creatures wear, by visual name. Each visual is read when a creature that wears it comes
/// online.
#[derive(Clone, Debug, Default)]
pub struct CreatureVisualConfigs {
  visuals: BTreeMap<String, Arc<CreatureVisualConfig>>,
}

impl CreatureVisualConfigs {
  /// Stores the `config` of `visual`. A config that changes nothing is stored too, so that each visual is read once.
  pub fn insert(&mut self, visual: &str, config: &Arc<CreatureVisualConfig>) {
    self.visuals.insert(String::from(visual), Arc::clone(config));
  }

  /// Returns the config of `visual`, or `None` for a visual that was not read or changes nothing.
  pub fn get(&self, visual: &str) -> Option<&CreatureVisualConfig> {
    self
      .visuals
      .get(visual)
      .map(Arc::as_ref)
      .filter(|config| !config.is_empty())
  }

  /// Returns whether `visual` was read.
  pub fn contains(&self, visual: &str) -> bool {
    self.visuals.contains_key(visual)
  }

  /// Returns the number of visuals that change something for their creatures.
  pub fn count(&self) -> usize {
    self.visuals.values().filter(|config| !config.is_empty()).count()
  }
}
