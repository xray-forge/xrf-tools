use xrf_renderer_core::ShaderStruct;

/// Cluster as the cull and the vertex shader read it: up to 128 triangles of one slot.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Cluster")]
pub(crate) struct StaticCluster {
  /// First index in the shared index arena.
  pub first_index: u32,
  pub triangles: u32,
  /// First vertex of its geometry in its layout's arena, to which its indices are relative.
  pub vertex_start: u32,
  /// Slot it is drawn as.
  pub slot: u32,
}
