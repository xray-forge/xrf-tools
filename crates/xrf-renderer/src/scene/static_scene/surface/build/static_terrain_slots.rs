use xrf_math::glam::UVec4;
use xrf_renderer_core::ShaderStruct;

/// Texture slots of a terrain surface: four details, their bumps and heights, blended by a mask.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "TerrainSlots")]
pub(crate) struct StaticTerrainSlots {
  /// Details weighted by the mask's red, green, blue and alpha.
  pub details: UVec4,
  /// Bumps, in the same order.
  pub bumps: UVec4,
  /// Heights, in the same order: the installation's own, or derived from the bumps.
  pub heights: UVec4,
  pub mask: u32,
  pub _pad: [u32; 3],
}
