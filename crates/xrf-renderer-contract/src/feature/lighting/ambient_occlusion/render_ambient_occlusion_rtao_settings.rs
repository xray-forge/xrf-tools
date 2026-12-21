use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// RTAO's trace: the rays each point casts a frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderAmbientOcclusionRtaoSettings {
  #[setting(
    min = RenderAmbientOcclusionRtaoSettings::RAYS_RANGE.0,
    max = RenderAmbientOcclusionRtaoSettings::RAYS_RANGE.1,
    recommended = [2, 8],
    wasted_above = 4
  )]
  pub rays: u32,
}

impl Default for RenderAmbientOcclusionRtaoSettings {
  /// Four rays a point, accumulated over VBAO's frames.
  fn default() -> Self {
    Self { rays: 4 }
  }
}

impl RenderAmbientOcclusionRtaoSettings {
  /// The least and most rays a point casts.
  pub const RAYS_RANGE: (u32, u32) = (1, 8);
}
