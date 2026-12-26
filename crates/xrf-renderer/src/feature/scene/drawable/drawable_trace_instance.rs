/// Instance of a drawable kind in a view's top level: structure, custom index, mask, and a row-major 3x4 transform. The
/// index is past the scene's instance table, or a movable object's own entry in it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawableTraceInstance<'a> {
  pub blas: &'a wgpu::Blas,
  pub custom_index: u32,
  pub mask: u8,
  pub transform: [f32; 12],
}
