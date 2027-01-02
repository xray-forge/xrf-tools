use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Transform from the scene-referred frame of linear lighting to display colours.
///
/// Gamma lighting always uses `ExtendedReinhard`.
///
/// `ExtendedReinhard` (Reinhard et al. 2002) is `x (1 + x / W²) / (1 + x)` per channel, white at 1.7, over
/// display-encoded light. `Agx` (Troy Sobotka) is a log encoding and a sigmoid over a rotated, inset gamut.
/// `PbrNeutral` (Khronos, 2024) leaves out its toe, which darkens the shadows.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderDisplayTransform {
  /// Extended Reinhard, which shows the authored levels as they were authored. Each channel clips separately, so bright
  /// colours shift to yellow and white.
  #[default]
  ExtendedReinhard,
  /// AgX, Blender's default view since 4.0, whose highlights roll off towards white without a hue shift.
  Agx,
  /// Khronos PBR Neutral, which keeps colours unchanged up to near white, then compresses and desaturates them. It
  /// suits materials that must look as authored.
  PbrNeutral,
}
