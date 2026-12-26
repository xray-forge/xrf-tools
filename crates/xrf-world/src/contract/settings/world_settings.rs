use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::contract::settings::world_grass_settings::WorldGrassSettings;

/// Settings of how the world plays host data, shared by every viewport ([`crate::World::set_settings`]).
///
/// Drawing settings belong to each view. Each setting is held to the bounds in its schema.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorldSettings {
  /// Selection of the host's creatures and shots that bend the grass.
  pub grass: WorldGrassSettings,
}
