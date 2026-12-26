use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

/// Uniform of the AI map's view: the grid's placement and the field shown.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "AiMap")]
pub(crate) struct AiMapUniform {
  /// Grid's lowest corner along x and z, a cell's side, and the height of a packed 0.
  pub origin: Vec4,
  /// Cells along z and along x, the field shown (`AiMapField`), and an unused word.
  pub cells: UVec4,
  /// Height of a packed 65535 above that of a packed 0.
  pub height: f32,
  pub _pad: [f32; 3],
}
