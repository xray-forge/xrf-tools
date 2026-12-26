use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Shadowed lamps that draw light shafts.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightShafts {
  /// Engine choice: in vanilla the lamps whose spawn or zone asks for shafts, in the extended engine every described
  /// one.
  #[default]
  Engine,
  /// Every shadowed lamp, with the engine's default shaft values unless it sets its own.
  Shadowed,
}
