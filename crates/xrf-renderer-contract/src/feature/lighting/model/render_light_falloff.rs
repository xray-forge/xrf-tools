use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Falloff of lamps at the anchored light level.
///
/// The authored level always uses the engine's falloff, and the physical level always the inverse square.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightFalloff {
  /// Inverse square of the distance to the bulb, brighter near it and dimmer towards the lamp's range. It gives as much
  /// light within the range as X-Ray's falloff does.
  #[default]
  Physical,
  /// X-Ray's `1 - d²/r²`, which lights rooms evenly.
  Engine,
}
