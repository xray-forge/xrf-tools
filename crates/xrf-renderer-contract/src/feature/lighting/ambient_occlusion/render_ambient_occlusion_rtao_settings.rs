use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Rays RTAO casts from each point every frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderAmbientOcclusionRtaoSettings {
  /// Rays traced from each point every frame; more give less noise and cost more GPU time.
  #[setting(
    min = RenderAmbientOcclusionRtaoSettings::RAYS_RANGE.0,
    max = RenderAmbientOcclusionRtaoSettings::RAYS_RANGE.1,
    recommended = [2, 8],
    wasted_above = 4
  )]
  pub rays: u32,
}

impl Default for RenderAmbientOcclusionRtaoSettings {
  /// Returns four rays a point, accumulated over as many frames as VBAO.
  fn default() -> Self {
    Self { rays: 4 }
  }
}

impl RenderAmbientOcclusionRtaoSettings {
  /// Allowed range of `rays`.
  pub const RAYS_RANGE: (u32, u32) = (1, 8);
}
