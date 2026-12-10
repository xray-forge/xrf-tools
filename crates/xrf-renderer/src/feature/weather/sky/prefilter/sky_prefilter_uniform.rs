use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;
use crate::feature::weather::sky::prefilter::sky_prefilter_pass::SkyPrefilterPass;

/// What filling one mip of the prefiltered sky cube reads as its `SkyPrefilter`: the mip, the roughness it stands for,
/// the directions sampled a texel, and its texels a side; then the first mip's texels a side and the first face filled.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "SkyPrefilter")]
pub(crate) struct SkyPrefilterUniform {
  pub level: Vec4,
  pub shape: Vec4,
}

impl SkyPrefilterUniform {
  /// Mip `level` of a cube, its faces filled from `face`.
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
