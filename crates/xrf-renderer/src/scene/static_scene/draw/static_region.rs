use xrf_renderer_core::ShaderStruct;

/// Region of a draw list in the visible list: its first entry and its capacity.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Region")]
pub(crate) struct StaticRegion {
  pub base: u32,
  pub capacity: u32,
}
