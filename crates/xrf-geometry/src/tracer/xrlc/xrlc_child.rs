/// One side of an [`crate::tracer::xrlc::xrlc_node::XrlcNode`]: the index of a node, or a face where Opcode's complete
/// tree left a single one (`AABBNoLeafNode::HasLeaf`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum XrlcChild {
  Face(u32),
  Node(u32),
}
