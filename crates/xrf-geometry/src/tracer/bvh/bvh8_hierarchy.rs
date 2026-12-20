use crate::tracer::bvh::bvh4_block::Bvh4Block;
use crate::tracer::bvh::bvh8_node::Bvh8Node;

/// A hierarchy eight boxes wide: its nodes, the root first, and its leaves' blocks, each leaf's in a run.
pub(crate) struct Bvh8Hierarchy {
  pub(crate) nodes: Vec<Bvh8Node>,
  pub(crate) blocks: Vec<Bvh4Block>,
}
