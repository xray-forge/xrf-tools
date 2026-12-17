use xrf_renderer_contract::RenderExposureSettings;
use xrf_renderer_core::ShaderStruct;

/// `MiddleGray`, as `shaders/frame/exposure.wgsl` declares it: the scale is `target / (luminance * weight + floor)`,
/// moved towards by `blend` of the way, or taken whole where the exposure starts over (`snap`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ExposureParams")]
pub(crate) struct ExposureUniform {
  pub target_gray: f32,
  pub weight: f32,
  pub floor_luminance: f32,
  pub blend: f32,
  /// One where the scale goes straight to where it would settle, as on a restarted view's first metered frame.
  pub snap: f32,
}

impl ExposureUniform {
  /// `(1, 0, 1)` lerped towards `(middle gray, 1, low luminance)` by the amount, as `phase_luminance` sets it.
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

  /// The step of a view starting over, straight to where the scale would settle.
  pub(crate) fn new_whole(settings: &RenderExposureSettings) -> Self {
    Self {
      snap: 1.0,
      ..Self::new(settings, 1.0)
    }
  }
}
