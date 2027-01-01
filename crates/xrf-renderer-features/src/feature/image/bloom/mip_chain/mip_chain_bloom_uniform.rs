use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderMipChainBloomSettings, RenderViewOptions};
use xrf_renderer_core::ShaderStruct;

/// Uniform of a mip-chain bloom stage, read by `shaders/frame/mip_chain_bloom.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "MipChainBloom")]
pub(crate) struct MipChainBloomUniform {
  /// Size of the stage's target, then of the frame, in texels.
  pub size: Vec4,
  /// Texel step of a blur in `xy`, the spread of a halving's or doubling's reads in target texels, and one when the
  /// stage reads the scene as stored and converts it to display values.
  pub spread: Vec4,
  /// Threshold, exposure, share of the sky, and vibrance.
  pub strengths: Vec4,
}

impl MipChainBloomUniform {
  /// Number of halvings below half the frame's size.
  pub(crate) const LEVELS: usize = 6;

  /// Returns the mip-chain bloom settings of a view, or `None` when it is unlit, wireframe or uses the engine's bloom.
  pub(crate) fn for_view(options: &RenderViewOptions) -> Option<RenderMipChainBloomSettings> {
    Some(options.features.mip_chain_bloom)
      .filter(|it| it.is_mip_chain() && options.mode.is_lit && !options.mode.is_wireframe)
  }

  /// Creates the uniform of a stage with a target of `target` texels, for a frame of `frame` texels.
  pub(crate) fn new(target: (u32, u32), frame: (u32, u32), settings: &RenderMipChainBloomSettings) -> Self {
    Self {
      size: Vec4::new(target.0 as f32, target.1 as f32, frame.0 as f32, frame.1 as f32),
      spread: Vec4::new(0.0, 0.0, settings.blur, 0.0),
      // todo: take the threshold, exposure and sky's share from the weather's `bloom_*` keys on request, as the game
      // does when its weather presets drive the bloom.
      strengths: Vec4::new(settings.threshold, settings.exposure, settings.sky, settings.vibrance),
    }
  }

  /// Returns the uniform with the scene read as stored.
  pub(crate) fn reading_scene(mut self) -> Self {
    self.spread.w = 1.0;
    self
  }

  /// Returns the uniform with a blur along `x` by one target texel.
  pub(crate) fn across(self) -> Self {
    Self {
      spread: Vec4::new(1.0 / self.size.x, 0.0, self.spread.z, 0.0),
      ..self
    }
  }

  /// Returns the uniform with a blur along `y` by one target texel.
  pub(crate) fn down(self) -> Self {
    Self {
      spread: Vec4::new(0.0, 1.0 / self.size.y, self.spread.z, 0.0),
      ..self
    }
  }

  /// Returns the frame's size halved `level` times, at least one texel a side; level one is half its size.
  pub(crate) fn get_level_size((width, height): (u32, u32), level: u32) -> (u32, u32) {
    let ratio: u32 = 1 << level;

    (width.div_ceil(ratio).max(1), height.div_ceil(ratio).max(1))
  }
}
