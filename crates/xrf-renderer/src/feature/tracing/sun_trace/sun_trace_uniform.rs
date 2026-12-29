use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::pass::view::noise_turn::NoiseTurn;

/// Angular radius of the sun in radians, within which the shadow's rays are drawn. It is the real sun's, about half a
/// degree across, so penumbras widen as in daylight.
const SUN_ANGULAR_RADIUS: f32 = 0.004_65;

/// Uniform of the traced sun shadow (`shaders/frame/sun_trace.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "SunTrace")]
pub(crate) struct SunTraceUniform {
  /// Direction to the sun, in view space.
  pub to_sun: Vec4,
  /// Tangent of the sun's angular radius, within which a ray's direction is drawn.
  pub spread: f32,
  /// Offset of each pixel's noise this frame, each way.
  pub noise_x: f32,
  pub noise_y: f32,
  /// Share of the sun the swaying trees take.
  pub foliage_strength: f32,
}

impl SunTraceUniform {
  /// Creates the uniform for the view space direction `to_sun` and the noise's `frame`. The swaying trees take
  /// `foliage_strength` of the sun.
  pub(crate) fn new(to_sun: Vec4, frame: u32, foliage_strength: f32) -> Self {
    let [noise_x, noise_y] = NoiseTurn::get_r2(frame, NoiseTurn::FRAMES);

    Self {
      to_sun,
      spread: SUN_ANGULAR_RADIUS.tan(),
      noise_x,
      noise_y,
      foliage_strength,
    }
  }
}
