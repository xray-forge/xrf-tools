/// A bone a vertex is skinned to and its weight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OgfVertexLink {
  pub bone: u16,
  pub weight: f32,
}
