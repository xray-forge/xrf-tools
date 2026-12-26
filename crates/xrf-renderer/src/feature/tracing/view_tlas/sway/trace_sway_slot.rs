use xrf_math::glam::Mat4;
use xrf_renderer_core::ShaderStruct;

/// Swaying tree instance for the trace's sway pass (`shaders/static/trace_sway.wgsl`): the matrix from renderer space
/// into the tree's own, the vertices in the tree arena, the place and the surface. The slots are in the order of their
/// output.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "TraceSwaySlot")]
pub(crate) struct TraceSwaySlot {
  pub to_local: Mat4,
  pub vertex_start: u32,
  pub vertex_count: u32,
  pub place: u32,
  pub surface: u32,
  /// First vertex in the output.
  pub first_out: u32,
  pub _pad: [u32; 3],
}
