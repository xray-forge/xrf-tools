use xrf_renderer_core::GraphTexture;

/// Graph handles of a view's `PreviousFrame`, valid for passes up to the volumetric light, which draws into its scene.
#[derive(Clone, Copy)]
pub(crate) struct PreviousFrameHandles {
  pub scene: GraphTexture,
  pub depth: GraphTexture,
}
