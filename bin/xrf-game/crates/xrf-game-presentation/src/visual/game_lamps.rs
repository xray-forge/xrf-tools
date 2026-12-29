use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_objects::EntityName;
use xrf_game_state::PlacementDefinitions;
use xrf_visual::ObjectLight;

/// Lights of the objects that a tree's definitions place, by level.
#[derive(Default)]
pub(crate) struct GameLamps {
  levels: HashMap<String, Arc<[ObjectLight]>>,
}

impl GameLamps {
  /// Lists the lights of `placements`.
  pub(crate) fn new(placements: &PlacementDefinitions) -> Self {
    let mut levels: HashMap<String, Vec<ObjectLight>> = HashMap::new();

    for (level, light) in placements.list_lights() {
      levels.entry(String::from(level)).or_default().push(light);
    }

    Self {
      levels: levels
        .into_iter()
        .map(|(level, lights)| (level, Arc::from(lights)))
        .collect(),
    }
  }

  /// Returns the lights on `level`; empty for a level without any.
  pub(crate) fn get(&self, level: &str) -> Arc<[ObjectLight]> {
    self
      .levels
      .get(EntityName::new(level).as_str())
      .cloned()
      .unwrap_or_default()
  }
}
