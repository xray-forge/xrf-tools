use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::contract::feature::image::bloom::render_mip_chain_bloom_settings::RenderMipChainBloomSettings;
use crate::contract::view::render_view_options::RenderViewOptions;

/// What a stage of the mip-chain bloom reads, as `shaders/frame/mip_chain_bloom.wgsl` takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "MipChainBloom")]
pub(crate) struct MipChainBloomUniform {
  /// The target the stage draws into, then the frame, in texels.
  pub size: Vec4,
  /// A blur's way, one target's texel along it; then how many target texels apart a halving's or a doubling's reads
  /// spread; and one where the stage reads the scene as it is held, which it takes as the display shows it.
  pub spread: Vec4,
  /// The threshold, the exposure, the sky's share and the vibrance.
  pub strengths: Vec4,
}

impl MipChainBloomUniform {
  /// Halvings below half the frame's size the bloom blurs down through and back up.
  pub(crate) const LEVELS: usize = 6;

  /// What a view blooms with in the engine's place, or none: the engine's asked for, unlit or wireframe.
  pub(crate) fn for_view(options: &RenderViewOptions) -> Option<RenderMipChainBloomSettings> {
    Some(options.features.mip_chain_bloom)
      .filter(|it| it.is_mip_chain() && options.mode.is_lit && !options.mode.is_wireframe)
  }

  /// A stage drawing into a target `target` texels across, for a frame `frame` texels across.
  pub(crate) fn new(target: (u32, u32), frame: (u32, u32), settings: &RenderMipChainBloomSettings) -> Self {
    Self {
      size: Vec4::new(target.0 as f32, target.1 as f32, frame.0 as f32, frame.1 as f32),
      spread: Vec4::new(0.0, 0.0, settings.blur.max(0.0), 0.0),
      // todo: take the threshold, exposure and sky's share from the weather's `bloom_*` keys on asking, as the game
      // does when its weather presets drive the bloom.
      strengths: Vec4::new(
        settings.threshold.max(0.0),
        settings.exposure.max(0.0),
        settings.sky.max(0.0),
        settings.vibrance.max(0.0),
      ),
    }
  }

  /// The same, reading the scene as it is held.
  pub(crate) fn reading_scene(mut self) -> Self {
    self.spread.w = 1.0;
    self
  }

  /// The same, blurring along `x` by a target's texel.
  pub(crate) fn across(self) -> Self {
    Self {
      spread: Vec4::new(1.0 / self.size.x, 0.0, self.spread.z, 0.0),
      ..self
    }
  }

  /// The same, blurring along `y` by a target's texel.
  pub(crate) fn down(self) -> Self {
    Self {
      spread: Vec4::new(0.0, 1.0 / self.size.y, self.spread.z, 0.0),
      ..self
    }
  }

  /// The size of a frame `(width, height)` halved `level` times, never under a texel: one is half its size.
  pub(crate) fn get_level_size((width, height): (u32, u32), level: u32) -> (u32, u32) {
    let ratio: u32 = 1 << level;

    (width.div_ceil(ratio).max(1), height.div_ceil(ratio).max(1))
  }
}
