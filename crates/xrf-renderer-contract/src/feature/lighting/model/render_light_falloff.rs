use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Falloff of lamps at the anchored light level.
///
/// The authored level always uses `Parabolic`, and the physical level always `InverseSquare`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightFalloff {
  /// Inverse square of the distance to the bulb, brighter near it and dimmer towards the lamp's range. It gives as much
  /// light within the range as `Parabolic` does.
  #[default]
  InverseSquare,
  /// `1 - d²/r²` of the distance and the range, which lights rooms evenly.
  Parabolic,
}
