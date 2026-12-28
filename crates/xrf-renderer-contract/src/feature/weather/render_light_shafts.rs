use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Shadowed lamps that scatter light shafts in the froxel volume.
///
/// `Engine` takes in vanilla the lamps whose spawn or zone asks for shafts, and in the extended engine every described
/// one.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightShafts {
  /// The lamps that the level gives shafts, as in X-Ray.
  #[default]
  Engine,
  /// Every shadowed lamp, with X-Ray's default shafts unless it has its own.
  Shadowed,
}
