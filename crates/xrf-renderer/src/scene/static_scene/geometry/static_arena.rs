use xrf_renderer_contract::VertexLayout;

/// Buffer of a static scene's geometry sized once for a level.
#[derive(Clone, Copy, Debug)]
pub(crate) enum StaticArena {
  Vertices(VertexLayout),
  Indices,
}
