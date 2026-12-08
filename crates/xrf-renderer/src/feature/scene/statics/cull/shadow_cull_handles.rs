use xrf_renderer_core::GraphBuffer;

/// A frame's shadow culls as its graph knows them (`ShadowCulls::add_cull_pass`): every view's visible list and draw
/// arguments, a view's draws reading its range of each.
#[derive(Clone, Copy)]
pub(crate) struct ShadowCullHandles {
  pub lists: GraphBuffer,
  pub args: GraphBuffer,
}
