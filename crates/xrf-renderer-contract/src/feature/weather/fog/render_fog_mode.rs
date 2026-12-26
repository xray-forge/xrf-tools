use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Type of fog.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderFogMode {
  /// The weather's distance fog, as in the engine.
  #[default]
  Distance,
  /// Distance fog that is thicker below a height, tinted towards the sun, with bright parts of the frame blurred into
  /// it.
  Height,
}
