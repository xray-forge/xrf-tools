use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Highest number of frames VBAO accumulates over.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAX_AMBIENT_OCCLUSION_ACCUMULATION: u32 = 32;

/// Settings of VBAO: `slices` directions around a pixel with `steps` depth reads along each, and the fields below.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderAmbientOcclusionVbaoSettings {
  /// Directions searched around each pixel; more give less noise and cost more GPU time.
  #[setting(
    min = RenderAmbientOcclusionVbaoSettings::SLICES_RANGE.0,
    max = RenderAmbientOcclusionVbaoSettings::SLICES_RANGE.1,
    recommended = [1, 2],
    wasted_above = 2
  )]
  pub slices: u32,
  /// Depth reads each way along a direction.
  #[setting(
    min = RenderAmbientOcclusionVbaoSettings::STEPS_RANGE.0,
    max = RenderAmbientOcclusionVbaoSettings::STEPS_RANGE.1,
    recommended = [4, 12],
    wasted_above = 12
  )]
  pub steps: u32,
  /// Depth behind a visible surface that counts as solid, in metres; light passes behind anything thinner.
  ///
  /// Above two metres it no longer differs from an infinitely thick occluder.
  #[setting(min = 0.01, max = 2)]
  pub thickness: f32,
  /// Share of the light bounced between the sides of a surface's creases that is added back.
  #[setting(min = 0, max = 1)]
  pub bounce: f32,
  /// Most frames each pixel's occlusion is averaged over; 1 averages none, which leaves the noise visible but still.
  #[setting(min = 1, max = RENDER_MAX_AMBIENT_OCCLUSION_ACCUMULATION, recommended = [4, 16])]
  pub accumulation: u32,
}

impl Default for RenderAmbientOcclusionVbaoSettings {
  /// Returns one slice of eight steps, the thickness of a grass clump, full bounce and eight frames.
  fn default() -> Self {
    Self {
      slices: 1,
      steps: 8,
      thickness: 0.25,
      bounce: 1.0,
      accumulation: 8,
    }
  }
}

impl RenderAmbientOcclusionVbaoSettings {
  /// Allowed ranges of `slices` and `steps`.
  pub const SLICES_RANGE: (u32, u32) = (1, 4);
  pub const STEPS_RANGE: (u32, u32) = (2, 16);
}
