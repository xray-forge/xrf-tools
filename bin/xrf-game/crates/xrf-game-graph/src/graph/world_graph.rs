use std::cmp::Reverse;

use xrf_collections::BinaryHeap;
use xrf_game_serialization::{StateHasher, StateKeySpace};
use xrf_math::glam::Vec3;

use crate::graph::graph_edge::GraphEdge;
use crate::graph::graph_level::GraphLevel;
use crate::graph::graph_level_distance::GraphLevelDistance;
use crate::graph::graph_vertex::GraphVertex;
use crate::graph::graph_vertex_id::GraphVertexId;
use crate::graph::level_id::LevelId;

/// World graph (`CGameGraph`): a few thousand vertices over all levels, joined by edges that offline objects walk.
///
/// [`crate::WorldGraphBuilder`] builds it, and it never changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldGraph {
  pub(super) levels: Vec<GraphLevel>,
  pub(super) vertices: Vec<GraphVertex>,
  /// Vertices of each level in id order, by the level's index.
  pub(super) level_vertices: Vec<Vec<GraphVertexId>>,
  /// Edges of every vertex, grouped by the vertex they leave in id order.
  pub(super) edges: Vec<GraphEdge>,
  /// End of each vertex's group in `edges`, which starts at the end of the one before.
  pub(super) edge_ends: Vec<u32>,
  /// Fingerprint of each level's part of the graph, by the level's index.
  pub(super) fingerprints: Vec<u64>,
}

impl StateKeySpace for WorldGraph {
  fn get_space(&self) -> &'static str {
    LevelId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self.levels.get(index as usize).map(|level| level.name.as_str())
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    (0..)
      .zip(&self.levels)
      .find(|(_, level)| level.name == key)
      .map(|(index, _)| index)
  }

  /// Covers the level's vertices with their ids and the edges out of them, so a load finds the levels whose saved
  /// vertices may stand elsewhere now.
  fn find_fingerprint(&self, index: u32) -> Option<u64> {
    self.fingerprints.get(index as usize).copied()
  }

  fn get_count(&self) -> u32 {
    self.levels.len() as u32
  }
}

impl WorldGraph {
  /// Longest path searched for an arrival on another level, in metres, before the straight-line fallback (`max_range`
  /// of `SGameLevel`).
  pub const ARRIVAL_RANGE: f32 = 6000.0;

  pub fn get_levels(&self) -> &[GraphLevel] {
    &self.levels
  }

  pub fn get_level(&self, id: LevelId) -> Option<&GraphLevel> {
    self.levels.get(id.get_index())
  }

  /// Returns the name of level `id`, or `None` for no level.
  pub fn get_level_name(&self, id: Option<LevelId>) -> Option<&str> {
    self.get_level(id?).map(|level| level.name.as_str())
  }

  /// Returns the level called `name`, ignoring case.
  pub fn find_level(&self, name: &str) -> Option<&GraphLevel> {
    self.levels.iter().find(|level| level.name.eq_ignore_ascii_case(name))
  }

  /// Returns a fingerprint of the whole graph: its levels by name, their vertices and their edges.
  pub fn get_fingerprint(&self) -> u64 {
    let mut hasher: StateHasher = StateHasher::default();

    for (level, fingerprint) in self.levels.iter().zip(&self.fingerprints) {
      hasher.write_value(&level.name);
      hasher.write_value(fingerprint);
    }

    hasher.get_hash()
  }

  /// Returns the number of vertices.
  pub fn len(&self) -> usize {
    self.vertices.len()
  }

  pub fn is_empty(&self) -> bool {
    self.vertices.is_empty()
  }

  /// Returns the number of edges, counting each direction.
  pub fn count_edges(&self) -> usize {
    self.edges.len()
  }

  pub fn get_vertex(&self, id: GraphVertexId) -> Option<&GraphVertex> {
    self.vertices.get(id.get_index())
  }

  /// Iterates over the vertices with their ids, in id order.
  pub fn iter_vertices(&self) -> impl Iterator<Item = (GraphVertexId, &GraphVertex)> {
    (0..).map(GraphVertexId::of_index).zip(&self.vertices)
  }

  /// Returns the edges out of `id`, or none for an unknown vertex.
  pub fn get_edges(&self, id: GraphVertexId) -> &[GraphEdge] {
    let index: usize = id.get_index();
    let Some(end) = self.edge_ends.get(index) else {
      return &[];
    };
    let start: u32 = index.checked_sub(1).map_or(0, |before| self.edge_ends[before]);

    &self.edges[start as usize..*end as usize]
  }

  /// Returns the straight-line distance between the game points of two vertices (`utils.graph_distance`), or `None` for
  /// an unknown vertex.
  pub fn get_distance(&self, from: GraphVertexId, to: GraphVertexId) -> Option<f32> {
    let from: Vec3 = self.get_vertex(from)?.game_point;
    let to: Vec3 = self.get_vertex(to)?.game_point;

    Some(from.distance(to))
  }

  /// Returns the vertex of graph level `level` whose level point is nearest to `position` in level space, the first of
  /// equals, or `None` when the level has none.
  pub fn find_nearest_on_level(&self, level: LevelId, position: Vec3) -> Option<GraphVertexId> {
    GraphVertex::find_nearest(self.list_on_level(level), position)
  }

  /// Returns the vertex where a jump from vertex `from` to graph level `level` arrives, as X-Ray's `jump_to_level`
  /// does.
  ///
  /// It is the level's nearest vertex along the edges within [`Self::ARRIVAL_RANGE`], or else the one whose game point
  /// is nearest to that of `from`. A `from` already on `level` returns itself. Returns `None` when the level has no
  /// vertex or `from` is unknown.
  pub fn find_level_arrival(&self, from: GraphVertexId, level: LevelId) -> Option<GraphVertexId> {
    let start: Vec3 = self.get_vertex(from)?.game_point;

    self.find_nearest_by_path(from, level).or_else(|| {
      self
        .list_on_level(level)
        .min_by(|(_, one), (_, other)| {
          one
            .game_point
            .distance_squared(start)
            .total_cmp(&other.game_point.distance_squared(start))
        })
        .map(|(id, _)| id)
    })
  }

  /// Lists the graph levels that an edge from the level of `from` leads into, within `range` metres of path, nearest
  /// first.
  ///
  /// Each distance is the path to the start of the nearest such edge, about where the level changer stands. A level
  /// reached only through another one is not listed. The list is empty when `from` is unknown.
  pub fn find_level_distances(&self, from: GraphVertexId, range: f32) -> Vec<GraphLevelDistance> {
    let Some(own) = self.get_vertex(from).map(|vertex| vertex.level) else {
      return Vec::new();
    };
    let mut found: Vec<GraphLevelDistance> = Vec::new();

    // The search reaches vertices by growing path length, so each level is first found at its nearest edge.
    self.search_paths(from, range, |id, distance| {
      if self.get_vertex(id).is_none_or(|vertex| vertex.level != own) {
        return None;
      }

      for edge in self.get_edges(id) {
        if let Some(level) = self.get_vertex(edge.to).map(|vertex| vertex.level)
          && level != own
          && !found.iter().any(|known| known.level == level)
        {
          found.push(GraphLevelDistance { level, distance });
        }
      }

      None::<()>
    });

    found
  }

  /// Returns the first vertex on `level` along the edges from `from` within [`Self::ARRIVAL_RANGE`], the lower id of
  /// equals.
  fn find_nearest_by_path(&self, from: GraphVertexId, level: LevelId) -> Option<GraphVertexId> {
    self.search_paths(from, Self::ARRIVAL_RANGE, |id, _| {
      self
        .get_vertex(id)
        .is_some_and(|vertex| vertex.level == level)
        .then_some(id)
    })
  }

  /// Visits the vertices within `range` of path from `from`, shortest path first (Dijkstra) and the lower id of equals,
  /// and returns the first result of `visit`.
  ///
  /// `visit` receives a vertex and its path length.
  fn search_paths<T>(
    &self,
    from: GraphVertexId,
    range: f32,
    mut visit: impl FnMut(GraphVertexId, f32) -> Option<T>,
  ) -> Option<T> {
    let mut distances: Vec<f32> = vec![f32::INFINITY; self.vertices.len()];
    // Distances are never negative, so their bit patterns sort like the values.
    let mut open: BinaryHeap<Reverse<(u32, GraphVertexId)>> = BinaryHeap::new();

    *distances.get_mut(from.get_index())? = 0.0;
    open.push(Reverse((0.0_f32.to_bits(), from)));

    while let Some(Reverse((bits, id))) = open.pop() {
      let distance: f32 = f32::from_bits(bits);

      if distance > range {
        return None;
      }

      if distance > distances[id.get_index()] {
        continue;
      }

      if let Some(found) = visit(id, distance) {
        return Some(found);
      }

      for edge in self.get_edges(id) {
        let through: f32 = distance + edge.distance;

        if let Some(known) = distances.get_mut(edge.to.get_index())
          && through < *known
        {
          *known = through;
          open.push(Reverse((through.to_bits(), edge.to)));
        }
      }
    }

    None
  }

  /// Iterates over the vertices on graph level `level` with their ids, in id order.
  fn list_on_level(&self, level: LevelId) -> impl Iterator<Item = (GraphVertexId, &GraphVertex)> {
    self
      .level_vertices
      .get(level.get_index())
      .into_iter()
      .flatten()
      .filter_map(|id| Some((*id, self.get_vertex(*id)?)))
  }
}
