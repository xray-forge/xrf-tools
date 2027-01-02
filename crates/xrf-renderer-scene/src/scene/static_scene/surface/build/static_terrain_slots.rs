use xrf_math::glam::UVec4;
use xrf_renderer_core::ShaderStruct;

/// Texture slots of a terrain surface: four details, their normal maps and heights, blended by a mask.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "TerrainSlots")]
pub struct StaticTerrainSlots {
  /// Details weighted by the mask's red, green, blue and alpha.
  pub details: UVec4,
  /// Normal maps, in the same order.
  pub normal_maps: UVec4,
  /// Heights, in the same order: the installation's own, or derived from the normal maps.
  pub heights: UVec4,
  pub mask: u32,
  pub _pad: [u32; 3],
}
