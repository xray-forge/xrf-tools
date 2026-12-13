use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::contract::settings::world_grass_settings::WorldGrassSettings;

/// How the world plays what a host gives it, the same for every viewport ([`crate::World::set_settings`]); what is
/// drawn of it is each view's own, each setting held to the bounds its schema describes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorldSettings {
  /// What of the host's creatures and shots bends the grass.
  pub grass: WorldGrassSettings,
}
