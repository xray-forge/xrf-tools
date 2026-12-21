use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// GTAO's search: the slices it turns about a pixel and the steps it takes each way along each.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderAmbientOcclusionGtaoSettings {
  #[setting(
    min = RenderAmbientOcclusionGtaoSettings::SLICES_RANGE.0,
    max = RenderAmbientOcclusionGtaoSettings::SLICES_RANGE.1,
    recommended = [2, 6],
    wasted_above = 6
  )]
  pub slices: u32,
  #[setting(
    min = RenderAmbientOcclusionGtaoSettings::STEPS_RANGE.0,
    max = RenderAmbientOcclusionGtaoSettings::STEPS_RANGE.1,
    recommended = [2, 4]
  )]
  pub steps: u32,
}

impl Default for RenderAmbientOcclusionGtaoSettings {
  /// XeGTAO's High: three slices of three steps.
  fn default() -> Self {
    Self { slices: 3, steps: 3 }
  }
}

impl RenderAmbientOcclusionGtaoSettings {
  /// The least and most slices, and steps, it searches.
  pub const SLICES_RANGE: (u32, u32) = (1, 9);
  pub const STEPS_RANGE: (u32, u32) = (1, 6);
}
