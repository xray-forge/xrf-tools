use xrf_renderer_contract::RenderExposureSettings;
use xrf_renderer_core::ShaderStruct;

/// Uniform `MiddleGray` of `shaders/frame/exposure.wgsl`: the target scale is `target / (luminance * weight + floor)`,
/// approached by `blend` or taken at once (`snap`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ExposureParams")]
pub(crate) struct ExposureUniform {
  pub target_gray: f32,
  pub weight: f32,
  pub floor_luminance: f32,
  pub blend: f32,
  /// One to take the target scale at once, as on the first metered frame after a restart.
  pub snap: f32,
}

impl ExposureUniform {
  /// Creates the uniform from `(1, 0, 1)` interpolated to `(middle gray, 1, low luminance)` by the amount, as in
  /// `phase_luminance`.
  pub(crate) fn new(settings: &RenderExposureSettings, blend: f32) -> Self {
    let amount: f32 = settings.amount;

    Self {
      target_gray: 1.0 + (settings.middle_gray - 1.0) * amount,
      weight: amount,
      floor_luminance: 1.0 + (settings.low_luminance - 1.0) * amount,
      blend,
      snap: 0.0,
    }
  }

  /// Creates the uniform of a restarted view, which takes the target scale at once.
  pub(crate) fn new_whole(settings: &RenderExposureSettings) -> Self {
    Self {
      snap: 1.0,
      ..Self::new(settings, 1.0)
    }
  }
}
