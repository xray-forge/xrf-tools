use xrf_math::glam::UVec4;
use xrf_renderer_core::ShaderStruct;

/// The texture slots a terrain surface lays over its base: four details and their bumps, weighed by a mask.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "TerrainSlots")]
pub(crate) struct StaticTerrainSlots {
  /// The details the mask's red, green, blue and alpha weigh.
  pub details: UVec4,
  /// Their bumps, in the same order.
  pub bumps: UVec4,
  /// Their heights, in the same order: an installation's own, or derived from their bumps.
  pub heights: UVec4,
  pub mask: u32,
  pub _pad: [u32; 3],
}
