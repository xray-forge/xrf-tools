use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::pass::view::noise_turn::NoiseTurn;

/// Settings of the lamps' traced shadows, as `shaders/frame/light_tracing.wgsl` takes them.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "LightTrace")]
pub(crate) struct LightTraceUniform {
  /// This frame's turn of each pixel's noise, in `x` and `y`.
  pub noise: Vec4,
}

impl LightTraceUniform {
  /// Creates the settings for the noise's `frame`.
  pub(crate) fn new(frame: u32) -> Self {
    let [x, y] = NoiseTurn::get_r2(frame, NoiseTurn::FRAMES);

    Self {
      noise: Vec4::new(x, y, 0.0, 0.0),
    }
  }
}
