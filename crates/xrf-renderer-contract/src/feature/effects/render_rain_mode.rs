use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Whether rain also leaves puddles; the engine's own surface wetting is drawn in both modes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderRainMode {
  /// X-Ray's wet surfaces only: splashes and running water near the camera, only while it rains.
  #[default]
  WetSurfaces,
  /// Puddles as well, on flat, low terrain: they fill with the rain, drain after it and reflect as the reflection
  /// settings say.
  Puddles,
}
