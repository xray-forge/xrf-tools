use xrf_math::Vector3d;

use crate::ai::ai_vertex::AiVertex;

/// Links and position of a node, packed two nodes to a cache line for the cover pass.
#[repr(align(32))]
#[derive(Clone, Copy, Debug)]
pub struct AiCoverNode {
  /// Left, forward, right and back, by node index; [`Self::NO_LINK`] for none.
  pub links: [u32; 4],
  pub position: Vector3d,
}

impl AiCoverNode {
  /// Link of a side with no neighbour, as in `AiVertex`.
  pub const NO_LINK: u32 = AiVertex::NO_LINK;
}

impl From<&AiVertex> for AiCoverNode {
  fn from(vertex: &AiVertex) -> Self {
    Self {
      links: vertex.links,
      position: vertex.position,
    }
  }
}
