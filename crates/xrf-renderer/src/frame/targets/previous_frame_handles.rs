use xrf_renderer_core::GraphTexture;

/// Graph handles of a view's `PreviousFrame`, valid for passes up to the sun shafts, which draw into its scene target.
#[derive(Clone, Copy)]
pub(crate) struct PreviousFrameHandles {
  pub scene: GraphTexture,
  pub depth: GraphTexture,
}
