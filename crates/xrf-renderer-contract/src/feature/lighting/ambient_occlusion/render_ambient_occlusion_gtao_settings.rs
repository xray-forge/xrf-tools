use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Search density of GTAO: `slices` directions around a pixel, with `steps` depth reads each way along each.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderAmbientOcclusionGtaoSettings {
  /// Directions searched around each pixel; more give less noise and cost more GPU time.
  #[setting(
    min = RenderAmbientOcclusionGtaoSettings::SLICES_RANGE.0,
    max = RenderAmbientOcclusionGtaoSettings::SLICES_RANGE.1,
    recommended = [2, 6],
    wasted_above = 6
  )]
  pub slices: u32,
  /// Depth reads each way along a direction.
  #[setting(
    min = RenderAmbientOcclusionGtaoSettings::STEPS_RANGE.0,
    max = RenderAmbientOcclusionGtaoSettings::STEPS_RANGE.1,
    recommended = [2, 4]
  )]
  pub steps: u32,
}

impl Default for RenderAmbientOcclusionGtaoSettings {
  /// Returns XeGTAO's High preset: three slices of three steps.
  fn default() -> Self {
    Self { slices: 3, steps: 3 }
  }
}

impl RenderAmbientOcclusionGtaoSettings {
  /// Allowed ranges of `slices` and `steps`.
  pub const SLICES_RANGE: (u32, u32) = (1, 9);
  pub const STEPS_RANGE: (u32, u32) = (1, 6);
}
