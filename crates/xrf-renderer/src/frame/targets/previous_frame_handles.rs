use xrf_renderer_core::GraphTexture;

/// A view's last frame (`PreviousFrame`) as the frame's graph holds it, for the passes up to the sun shafts, which draw
/// this frame on into its scene's target.
#[derive(Clone, Copy)]
pub(crate) struct PreviousFrameHandles {
  pub scene: GraphTexture,
  pub depth: GraphTexture,
}
