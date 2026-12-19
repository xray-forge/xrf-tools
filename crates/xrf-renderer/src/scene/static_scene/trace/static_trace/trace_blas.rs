/// A bottom-level structure and whether it is built yet: made as its geometry comes in, built when the budget of a frame
/// reaches it, and only then stood in the top level.
pub(super) struct TraceBlas {
  pub(super) blas: wgpu::Blas,
  pub(super) is_built: bool,
}
