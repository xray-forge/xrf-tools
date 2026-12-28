use xrf_renderer_contract::StaticLayout;

/// Buffer of a static scene's geometry sized once for a level.
#[derive(Clone, Copy, Debug)]
pub(crate) enum StaticArena {
  Vertices(StaticLayout),
  Indices,
}
