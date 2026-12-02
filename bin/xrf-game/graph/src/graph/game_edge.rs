use crate::id::game_vertex_id::GameVertexId;

/// Game graph edge: target vertex and ground distance in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameEdge {
  pub to: GameVertexId,
  pub distance: f32,
}
