use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_game_objects::ObjectId;

use crate::config::creature_visual_config::CreatureVisualConfig;

/// What each creature's visual gives its hits, read once at a new game by whoever reads the visuals, one reading
/// shared by every creature of a visual. A creature missing has a visual that changes nothing.
#[derive(Clone, Debug, Default)]
pub struct CreatureVisualConfigs {
  creatures: BTreeMap<ObjectId, Arc<CreatureVisualConfig>>,
}

impl CreatureVisualConfigs {
  /// Gives creature `id` what its visual's `config` gives, leaving out one that changes nothing.
  pub fn insert(&mut self, id: ObjectId, config: &Arc<CreatureVisualConfig>) {
    if !config.is_empty() {
      self.creatures.insert(id, Arc::clone(config));
    }
  }

  /// Returns what creature `id`'s visual gives its hits; `None` for one whose visual changes nothing.
  pub fn get(&self, id: ObjectId) -> Option<&CreatureVisualConfig> {
    self.creatures.get(&id).map(Arc::as_ref)
  }

  /// Returns how many creatures' visuals change what their sections give.
  pub fn count(&self) -> usize {
    self.creatures.len()
  }
}
