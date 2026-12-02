/// A drawable kind's instance in a view's own top level, after the scene's: its structure, the custom index a hit on it
/// reads (a sentinel past the scene's instance table, which the trace's shaders tell the kind by, or a movable object's
/// own entry of it), its mask, and where it stands, as three rows of a row-major 3x4.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawableTraceInstance<'a> {
  pub blas: &'a wgpu::Blas,
  pub custom_index: u32,
  pub mask: u8,
  pub transform: [f32; 12],
}
