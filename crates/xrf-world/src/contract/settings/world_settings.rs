use serde::{Deserialize, Serialize};

use crate::contract::settings::world_grass_settings::WorldGrassSettings;

/// How the world plays what a host gives it, the same for every viewport ([`crate::World::set_settings`]); what is
/// drawn of it is each view's own.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSettings {
  /// What of the host's creatures and shots bends the grass.
  pub grass: WorldGrassSettings,
}

impl WorldSettings {
  /// Clamps every setting to its bounds.
  pub fn hold_to_bounds(&mut self) {
    self.grass.hold_to_bounds();
  }
}
