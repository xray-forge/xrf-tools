use std::cmp::Reverse;

use xray_spawn::{GameVertexId, GraphEdge, SpawnGraphsChunk};
use xrf_collections::BinaryHeap;

/// Start position of the actor on another level, `CGameSpawnConstructor::process_actor`.
///
/// Takes the first vertex of that level reached by a game graph search from the actor's vertex, or else the level's
/// vertex nearest to the actor in the world. The search is `CAStar` without an estimate: vertices close by distance,
/// the most recently opened first among equals, as in the engine's bucket list, and never reopen.
pub(crate) struct SpawnActorStart;

impl SpawnActorStart {
  /// Finds the vertex on level `level_id` for an actor at vertex `from`; `None` when the level has no vertex.
  pub(crate) fn find_vertex(graph: &SpawnGraphsChunk, from: GameVertexId, level_id: u8) -> Option<GameVertexId> {
    Self::search(graph, from, level_id).or_else(|| Self::find_nearest(graph, from, level_id))
  }

  fn search(graph: &SpawnGraphsChunk, from: GameVertexId, level_id: u8) -> Option<GameVertexId> {
    let edges: Vec<&[GraphEdge]> = Self::get_edges(graph);
    let mut distances: Vec<Option<f32>> = vec![None; graph.vertices.len()];
    let mut closed: Vec<bool> = vec![false; graph.vertices.len()];
    // By distance, then the most recently opened first; a vertex reached by a shorter path is pushed again.
    let mut open: BinaryHeap<(Reverse<u32>, u32, GameVertexId)> = BinaryHeap::new();
    let mut opened: u32 = 0;

    distances[from.get_index()] = Some(0.0);
    open.push((Reverse(0.0f32.to_bits()), opened, from));

    while let Some((Reverse(bits), _, vertex)) = open.pop() {
      let distance: f32 = f32::from_bits(bits);

      if closed[vertex.get_index()] || distances[vertex.get_index()] != Some(distance) {
        continue;
      }

      if graph.vertices[vertex.get_index()].level_id == level_id {
        return Some(vertex);
      }

      closed[vertex.get_index()] = true;

      for edge in edges[vertex.get_index()] {
        let target: usize = edge.game_vertex_id.get_index();
        let reached: f32 = distance + edge.distance;

        if closed[target] || distances[target].is_some_and(|known| known <= reached) {
          continue;
        }

        distances[target] = Some(reached);
        opened += 1;
        // Distances are never negative, so their bits sort in the same order.
        open.push((Reverse(reached.to_bits()), opened, edge.game_vertex_id));
      }
    }

    None
  }

  /// Finds the level's vertex whose game point is nearest to the actor's, the first of equals.
  fn find_nearest(graph: &SpawnGraphsChunk, from: GameVertexId, level_id: u8) -> Option<GameVertexId> {
    let origin = graph.vertices[from.get_index()].game_point;
    let mut best: Option<(GameVertexId, f32)> = None;

    for (id, vertex) in (0..).map(GameVertexId).zip(&graph.vertices) {
      if vertex.level_id != level_id {
        continue;
      }

      let (dx, dy, dz) = (
        vertex.game_point.x - origin.x,
        vertex.game_point.y - origin.y,
        vertex.game_point.z - origin.z,
      );
      let distance: f32 = dx * dx + dy * dy + dz * dz;

      if best.is_none_or(|(_, known)| distance < known) {
        best = Some((id, distance));
      }
    }

    best.map(|(id, _)| id)
  }

  /// Returns the edges of each vertex as slices of the graph's edges.
  fn get_edges(graph: &SpawnGraphsChunk) -> Vec<&[GraphEdge]> {
    let mut start: usize = 0;

    graph
      .vertices
      .iter()
      .map(|vertex| {
        let end: usize = start + usize::from(vertex.edges_count);
        let edges: &[GraphEdge] = &graph.edges[start..end];

        start = end;
        edges
      })
      .collect()
  }
}
