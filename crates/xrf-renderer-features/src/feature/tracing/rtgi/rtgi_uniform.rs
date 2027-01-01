use xrf_math::glam::Vec2;
use xrf_renderer_core::ShaderStruct;

use crate::pass::view::noise_turn::NoiseTurn;

/// Longest reach of a bounce's ray in metres, past which its light has fallen off.
const REACH: f32 = 30.0;

/// Uniform of the traced indirect light (`shaders/frame/rtgi.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Rtgi")]
pub(crate) struct RtgiUniform {
  /// Offset of each pixel's noise this frame, each way.
  pub noise: Vec2,
  /// Reach of a ray, in metres.
  pub reach: f32,
  /// Intensity of the light.
  pub intensity: f32,
}

impl RtgiUniform {
  /// Creates the uniform for the noise's `frame` and the light's `intensity`.
  pub(crate) fn new(frame: u32, intensity: f32) -> Self {
    let [x, y] = NoiseTurn::get_r2(frame, NoiseTurn::FRAMES);

    Self {
      noise: Vec2::new(x, y),
      reach: REACH,
      intensity,
    }
  }
}
