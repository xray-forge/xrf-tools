use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_objects::PlacementKey;
use xrf_visual::ObjectLight;

/// Lights that placed objects give, each by the key of its object, as a lamp's.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PlacementLights {
  lights: HashMap<PlacementKey, Arc<ObjectLight>>,
}

impl PlacementLights {
  pub(crate) fn new(lights: impl IntoIterator<Item = (PlacementKey, ObjectLight)>) -> Self {
    Self {
      lights: lights.into_iter().map(|(key, light)| (key, Arc::new(light))).collect(),
    }
  }

  /// Returns the light that the object `key` gives, if any.
  pub(crate) fn find(&self, key: &PlacementKey) -> Option<&Arc<ObjectLight>> {
    self.lights.get(key)
  }
}
