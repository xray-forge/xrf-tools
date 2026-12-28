use crate::graph::graph_vertex_id::GraphVertexId;

/// Edge out of a vertex: its target vertex and its length along the ground in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphEdge {
  pub to: GraphVertexId,
  pub distance: f32,
}
