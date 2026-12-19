/// One geometry as a static arena holds it: its vertices, `StaticLayout::STRIDE` words each, and its indices, which
/// count from its first vertex. Empty where there is nothing of it to draw.
#[derive(Clone, Debug, Default)]
pub struct StaticGeometryWords {
  pub words: Vec<u32>,
  pub indices: Vec<u32>,
}
