use xrf_math::Vector3d;

use crate::ai::ai_vertex::AiVertex;

/// A node as the cover pass walks the map over and over: its links and where it stands, two nodes to a cache line.
#[repr(align(32))]
#[derive(Clone, Copy, Debug)]
pub struct AiCoverNode {
  /// Left, forward, right and back, by node index; [`Self::NO_LINK`] for none.
  pub links: [u32; 4],
  pub position: Vector3d,
}

impl AiCoverNode {
  /// [`AiVertex::NO_LINK`].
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
