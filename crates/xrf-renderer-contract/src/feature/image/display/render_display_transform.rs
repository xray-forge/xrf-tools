use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Transform from the scene-referred frame of linear lighting to display colours.
///
/// Gamma lighting always uses the engine's curve.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderDisplayTransform {
  /// Engine curve `x (1 + x / W²) / (1 + x)` per channel, white at 1.7, over display-encoded light.
  ///
  /// It shows the authored levels as the engine does. Each channel clips separately, so bright colours shift to yellow
  /// and white.
  #[default]
  Engine,
  /// AgX (Troy Sobotka; Blender's default view since 4.0): a log encoding and a sigmoid over a rotated, inset gamut.
  ///
  /// Highlights roll off towards white without a hue shift.
  Agx,
  /// Khronos PBR Neutral (2024): keeps colours unchanged up to a shoulder near white, then compresses and desaturates
  /// them.
  ///
  /// It suits materials that must look as authored. Its toe, which darkens the shadows, is left out.
  PbrNeutral,
}
