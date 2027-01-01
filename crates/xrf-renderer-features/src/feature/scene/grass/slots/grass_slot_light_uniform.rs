use xrf_math::glam::IVec4;
use xrf_renderer_core::ShaderStruct;

/// Uniform of the slots' light view: the slot grid's size, the negated world slot of its first cell, and the value
/// shown (`GrassSlotValue`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "GrassSlotLight")]
pub(crate) struct GrassSlotLightUniform {
  pub grid: IVec4,
  pub value: u32,
  pub _pad: [u32; 3],
}
