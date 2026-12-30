/// Bones that move the vertices of a mesh.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshSkin {
  /// Bones of each vertex, by their place in the model's skeleton. An unused link names bone 0 at weight 0.
  pub bones: Vec<[u16; Self::LINKS]>,
  /// Share of each of those bones, which sum to one.
  pub weights: Vec<[f32; Self::LINKS]>,
}

impl MeshSkin {
  /// Most bones that move one vertex.
  pub const LINKS: usize = 4;
}
