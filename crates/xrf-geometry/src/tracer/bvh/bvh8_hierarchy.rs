use crate::tracer::bvh::bvh8_leaf::Bvh8Leaf;
use crate::tracer::bvh::bvh8_node::Bvh8Node;

/// A hierarchy eight boxes wide: its nodes, the root first, and its leaves.
pub(crate) struct Bvh8Hierarchy {
  pub(crate) nodes: Vec<Bvh8Node>,
  pub(crate) leaves: Vec<Bvh8Leaf>,
}
