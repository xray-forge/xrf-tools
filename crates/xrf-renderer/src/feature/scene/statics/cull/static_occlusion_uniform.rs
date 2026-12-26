use xrf_math::glam::{Mat4, Vec2};
use xrf_renderer_core::ShaderStruct;

/// View a depth pyramid was reduced through, as `shaders/static/cull.wgsl` declares it.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Occlusion")]
pub(crate) struct StaticOcclusionUniform {
  pub view: Mat4,
  pub projection: Mat4,
  /// Size of the pyramid's first level.
  pub size: Vec2,
  pub levels: u32,
  /// Whether the pyramid holds depth drawn through this view.
  pub has_history: u32,
}

impl StaticOcclusionUniform {
  /// Returns this view with `has_history` set by `is_held`.
  pub(crate) fn with_history(self, is_held: bool) -> Self {
    Self {
      has_history: u32::from(is_held),
      ..self
    }
  }
}
