/// Bottom-level structure with its triangle count and whether it is built; the top level uses only built ones.
pub(super) struct TraceBlas {
  pub(super) blas: wgpu::Blas,
  pub(super) triangles: u64,
  pub(super) is_built: bool,
}
