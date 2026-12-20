/// A bottom-level structure, the triangles its build goes by, and whether it is built yet: made as its geometry comes
/// in, built when the budget of a frame reaches it, and only then stood in the top level.
pub(super) struct TraceBlas {
  pub(super) blas: wgpu::Blas,
  pub(super) triangles: u64,
  pub(super) is_built: bool,
}
