use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;
use crate::feature::weather::sky::prefilter::sky_prefilter_pass::SkyPrefilterPass;

/// Settings of filling one mip of the prefiltered sky cube, as the shader's `SkyPrefilter`.
///
/// `level` holds the mip, its roughness, the directions sampled for each texel and its side in texels. `shape` holds
/// the side of the first mip and the first face to fill.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "SkyPrefilter")]
pub(crate) struct SkyPrefilterUniform {
  pub level: Vec4,
  pub shape: Vec4,
}

impl SkyPrefilterUniform {
  /// Creates the settings of mip `level` of a cube, filled from `face` on.
  pub(crate) fn new(cube: &SkyPrefilter, level: usize, face: u32) -> Self {
    Self {
      level: Vec4::new(
        level as f32,
        level as f32 / cube.levels.len().saturating_sub(1).max(1) as f32,
        SkyPrefilterPass::SAMPLES as f32,
        cube.levels[level].size as f32,
      ),
      shape: Vec4::new(cube.probe.get_size() as f32, face as f32, 0.0, 0.0),
    }
  }
}
