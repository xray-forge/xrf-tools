use xrf_renderer_core::GraphBuffer;

/// Graph handles of the cards built this frame: their corners, triangle records and indirect draw.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GrassCardHandles {
  pub vertices: GraphBuffer,
  pub triangles: GraphBuffer,
  pub draw: GraphBuffer,
}
