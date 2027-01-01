use xrf_renderer_core::GraphTexture;

/// Traced indirect light of a frame, and the distance each pixel's ray went, for ray reconstruction.
#[derive(Clone, Copy)]
pub struct RtgiOutput {
  pub light: GraphTexture,
  pub hits: GraphTexture,
}
