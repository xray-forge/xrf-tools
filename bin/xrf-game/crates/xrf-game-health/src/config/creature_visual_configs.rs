use std::collections::BTreeMap;
use std::sync::Arc;

use crate::config::creature_visual_config::CreatureVisualConfig;

/// What each visual gives the hits of creatures wearing it, by the visual's name as the registry's visual rows name it,
/// read by whoever reads the visuals as creatures wearing one come online. A visual missing, or read and changing
/// nothing, changes nothing.
#[derive(Clone, Debug, Default)]
pub struct CreatureVisualConfigs {
  visuals: BTreeMap<String, Arc<CreatureVisualConfig>>,
}

impl CreatureVisualConfigs {
  /// Gives visual `visual` what its `config` gives, kept even when it changes nothing so the visual is read once.
  pub fn insert(&mut self, visual: &str, config: &Arc<CreatureVisualConfig>) {
    self.visuals.insert(String::from(visual), Arc::clone(config));
  }

  /// Returns what visual `visual` gives its creatures' hits; `None` for one unread or changing nothing.
  pub fn get(&self, visual: &str) -> Option<&CreatureVisualConfig> {
    self
      .visuals
      .get(visual)
      .map(Arc::as_ref)
      .filter(|config| !config.is_empty())
  }

  /// Whether visual `visual` was read, whatever it gives.
  pub fn contains(&self, visual: &str) -> bool {
    self.visuals.contains_key(visual)
  }

  /// Returns how many visuals change what their creatures' sections give.
  pub fn count(&self) -> usize {
    self.visuals.values().filter(|config| !config.is_empty()).count()
  }
}
