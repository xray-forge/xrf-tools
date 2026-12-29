//! Lights that objects of the game give.

use std::sync::Arc;

use xrf_game_objects::{ObjectRecord, PlacementKey};
use xrf_visual::ObjectLight;

use crate::spawn::placement::placement_lights::PlacementLights;
use crate::state::game_state::GameState;

impl GameState {
  /// Returns the light that the placement of the object of `record` gives, if any.
  pub(crate) fn find_light(&self, record: &ObjectRecord) -> Option<Arc<ObjectLight>> {
    let key: &PlacementKey = record.placement.as_ref()?;

    let lights: &PlacementLights = if record.is_level_scoped {
      &self.level.contents.lights
    } else {
      &self.static_data.lights
    };

    lights.find(key).cloned()
  }
}
