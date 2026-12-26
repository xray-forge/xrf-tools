use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderAmbientOcclusionSettings;
use xrf_renderer_core::ShaderStruct;

/// XeGTAO's `FinalValuePower`, the exponent at a strength of one.
const FINAL_POWER: f32 = 2.2;

/// XeGTAO's `RadiusMultiplier`, which widens the radius to offset the screen-space bias towards less occlusion.
const RADIUS_MULTIPLIER: f32 = 1.457;

/// Longest horizon search, as a share of the search target's height.
const MAX_REACH: f32 = 0.25;

/// Occlusion search settings, as `shaders/frame/ambient_occlusion.wgsl` declares them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "AmbientOcclusion")]
pub(crate) struct AmbientOcclusionUniform {
  pub radius: f32,
  pub power: f32,
  /// Metres one pixel of the search target spans one metre from the camera.
  pub spread: f32,
  /// Longest horizon search, in pixels of the search target.
  pub reach: f32,
  /// Slices about a pixel, and the steps each way along each.
  pub slices: u32,
  pub steps: u32,
}

impl AmbientOcclusionUniform {
  /// Creates the settings for a search target of the given size and the camera's projection.
  pub(crate) fn new(settings: &RenderAmbientOcclusionSettings, projection: Mat4, (width, height): (u32, u32)) -> Self {
    Self {
      radius: settings.radius * RADIUS_MULTIPLIER,
      power: FINAL_POWER * settings.strength,
      // The projection's first element is clip x over view x at one metre.
      spread: 2.0 / (projection.x_axis.x * width.max(1) as f32),
      reach: (height as f32 * MAX_REACH).max(1.0),
      slices: settings.gtao.slices,
      steps: settings.gtao.steps,
    }
  }
}
