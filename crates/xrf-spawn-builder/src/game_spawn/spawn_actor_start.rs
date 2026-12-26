use std::cmp::Reverse;

use xrf_collections::BinaryHeap;
use xrf_spawn::{GraphEdge, SpawnGraphsChunk};

/// Start position of the actor on another level, `CGameSpawnConstructor::process_actor`.
///
/// Takes the first vertex of that level reached by a game graph search from the actor's vertex, or else the level's
/// vertex nearest to the actor in the world. The search is `CAStar` without an estimate: vertices close by distance,
/// the most recently opened first among equals, as in the engine's bucket list, and never reopen.
pub(crate) struct SpawnActorStart;

impl SpawnActorStart {
  /// Finds the vertex on level `level_id` for an actor at vertex `from`; `None` when the level has no vertex.
  pub(crate) fn find_vertex(graph: &SpawnGraphsChunk, from: u16, level_id: u8) -> Option<u16> {
    Self::search(graph, from, level_id).or_else(|| Self::find_nearest(graph, from, level_id))
  }

  fn search(graph: &SpawnGraphsChunk, from: u16, level_id: u8) -> Option<u16> {
    let edges: Vec<&[GraphEdge]> = Self::get_edges(graph);
    let mut distances: Vec<Option<f32>> = vec![None; graph.vertices.len()];
    let mut closed: Vec<bool> = vec![false; graph.vertices.len()];
    // By distance, then the most recently opened first; a vertex reached by a shorter path is pushed again.
    let mut open: BinaryHeap<(Reverse<u32>, u32, u16)> = BinaryHeap::new();
    let mut opened: u32 = 0;

    distances[usize::from(from)] = Some(0.0);
    open.push((Reverse(0.0f32.to_bits()), opened, from));

    while let Some((Reverse(bits), _, vertex)) = open.pop() {
      let distance: f32 = f32::from_bits(bits);

      if closed[usize::from(vertex)] || distances[usize::from(vertex)] != Some(distance) {
        continue;
      }

      if graph.vertices[usize::from(vertex)].level_id == level_id {
        return Some(vertex);
      }

      closed[usize::from(vertex)] = true;

      for edge in edges[usize::from(vertex)] {
        let target: usize = usize::from(edge.game_vertex_id);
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
  fn find_nearest(graph: &SpawnGraphsChunk, from: u16, level_id: u8) -> Option<u16> {
    let origin = graph.vertices[usize::from(from)].game_point;
    let mut best: Option<(u16, f32)> = None;

    // The merge checked that vertex ids fit in 16 bits.
    for (index, vertex) in (0..=u16::MAX).zip(&graph.vertices) {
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
        best = Some((index, distance));
      }
    }

    best.map(|(index, _)| index)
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
