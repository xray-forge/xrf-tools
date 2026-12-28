use xrf_math::glam::Vec4;

/// Corner of an impostor's facet, as `static/records.wgsl` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct StaticImpostorCorner {
  /// Position, then the hemisphere term.
  pub position: Vec4,
  /// Atlas coordinate, the sun term, then zero.
  pub shading: Vec4,
}
