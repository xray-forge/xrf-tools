use xrf_renderer_core::ShaderStruct;

use crate::scene::level::level_time::LevelTime;

/// Noise shared by the light shafts (`fx\fx_noise`): its slot and the scroll of its two reads, each wrapped to one
/// repeat.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "VolumetricLights")]
pub(crate) struct VolumetricLightsUniform {
  pub noise: u32,
  /// Scroll of the first read across, then of the second read down.
  pub scroll: f32,
  pub scroll_down: f32,
}

impl VolumetricLightsUniform {
  /// Noise scroll per second, the engine's global seconds over 100, and the second read's share of it.
  const SCROLL: f64 = 0.01;
  const SCROLL_DOWN: f64 = 0.70091;

  /// Creates the uniform for the noise in slot `noise`, scrolled to level time `time`.
  pub(crate) fn new(noise: u32, time: LevelTime) -> Self {
    Self {
      noise,
      scroll: time.get_turns(Self::SCROLL),
      scroll_down: time.get_turns(Self::SCROLL * Self::SCROLL_DOWN),
    }
  }
}
