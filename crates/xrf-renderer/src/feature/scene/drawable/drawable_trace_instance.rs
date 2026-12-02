/// Drawable kind instance in a view's top level after the scene's: structure, custom index (a sentinel past the scene's
/// instance table, or a movable object's own entry), mask, and transform as three row-major 3x4 rows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawableTraceInstance<'a> {
  pub blas: &'a wgpu::Blas,
  pub custom_index: u32,
  pub mask: u8,
  pub transform: [f32; 12],
}
