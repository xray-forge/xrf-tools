use crate::id::game_vertex_id::GameVertexId;

/// Edge of the game graph: its target vertex and its length along the ground in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameEdge {
  pub to: GameVertexId,
  pub distance: f32,
}
