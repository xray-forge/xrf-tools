use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Shadowed lamps that scatter light shafts in the froxel volume.
///
/// `PerLight` takes the lamps that have shafts of their own (`RenderLightVolumetrics::is_enabled`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightShafts {
  /// The lamps that the level gives shafts of their own.
  #[default]
  PerLight,
  /// Every shadowed lamp, with default shafts unless it has its own.
  Shadowed,
}
