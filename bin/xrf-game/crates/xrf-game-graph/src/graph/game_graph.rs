use std::cmp::Reverse;
use std::collections::BinaryHeap;

use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::Vec3;
use xrf_spawn::{GraphEdge, GraphVertex, SpawnGraphsChunk};

use crate::graph::game_edge::GameEdge;
use crate::graph::game_graph_level::GameGraphLevel;
use crate::graph::game_graph_level_distance::GameGraphLevelDistance;
use crate::graph::game_vertex::GameVertex;
use crate::id::game_vertex_id::GameVertexId;

/// Game graph (`CGameGraph`): a few thousand vertices over every level, joined by edges, which offline objects walk.
/// Read once from the spawn's graph chunk and never changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameGraph {
  levels: Vec<GameGraphLevel>,
  vertices: Vec<GameVertex>,
  edges: Vec<GameEdge>,
}

impl GameGraph {
  /// Path length a level arrival is searched to before the straight-line fallback (`SGameLevel`'s `max_range`).
  pub const ARRIVAL_RANGE: f32 = 6000.0;

  /// Reads the graph from a spawn's graph chunk, without the cross tables.
  ///
  /// # Errors
  ///
  /// Returns an error when a vertex's edges lie outside the edge table or there are more vertices than 16-bit ids
  /// allow.
  pub fn of_spawn(graphs: &SpawnGraphsChunk) -> XrfResult<Self> {
    if graphs.vertices.len() > usize::from(u16::MAX) {
      return Err(XrfError::invalid(format!(
        "The game graph holds {} vertices, past the sixteen-bit ids that name them",
        graphs.vertices.len()
      )));
    }

    let mut vertices: Vec<GameVertex> = Vec::with_capacity(graphs.vertices.len());
    let mut edges: Vec<GameEdge> = Vec::with_capacity(graphs.edges.len());

    for (index, vertex) in graphs.vertices.iter().enumerate() {
      let vertex_edges: &[GraphEdge] = graphs
        .get_edges(vertex)
        .ok_or_else(|| XrfError::invalid(format!("Game vertex {index}'s edges lie off the edge table")))?;
      let first_edge: u32 = u32::try_from(edges.len())
        .map_err(|_| XrfError::invalid(String::from("The game graph holds more edges than a u32 counts")))?;

      edges.extend(vertex_edges.iter().map(|edge| GameEdge {
        to: GameVertexId(edge.game_vertex_id),
        distance: edge.distance,
      }));
      vertices.push(Self::create_vertex(vertex, first_edge));
    }

    Ok(Self {
      levels: graphs
        .levels
        .iter()
        .map(|level| GameGraphLevel {
          id: level.id,
          name: level.name.clone(),
          section: level.section.clone(),
        })
        .collect(),
      vertices,
      edges,
    })
  }

  pub fn get_levels(&self) -> &[GameGraphLevel] {
    &self.levels
  }

  /// Finds level `name`, ignoring case.
  pub fn find_level(&self, name: &str) -> Option<&GameGraphLevel> {
    self.levels.iter().find(|level| level.name.eq_ignore_ascii_case(name))
  }

  /// Returns the vertex count.
  pub fn len(&self) -> usize {
    self.vertices.len()
  }

  pub fn is_empty(&self) -> bool {
    self.vertices.is_empty()
  }

  /// Returns the edge count, each direction counted.
  pub fn count_edges(&self) -> usize {
    self.edges.len()
  }

  pub fn get_vertex(&self, id: GameVertexId) -> Option<&GameVertex> {
    self.vertices.get(id.get_index())
  }

  /// Returns the edges leaving `id`; empty for an unknown vertex.
  pub fn get_edges(&self, id: GameVertexId) -> &[GameEdge] {
    self.get_vertex(id).map_or(&[], |vertex| {
      let first: usize = vertex.first_edge as usize;

      self
        .edges
        .get(first..first + usize::from(vertex.edge_count))
        .unwrap_or(&[])
    })
  }

  /// Returns the straight-line distance between two vertices' game points (`utils.graph_distance`); `None` for an
  /// unknown vertex.
  pub fn get_distance(&self, from: GameVertexId, to: GameVertexId) -> Option<f32> {
    let from: Vec3 = self.get_vertex(from)?.game_point;
    let to: Vec3 = self.get_vertex(to)?.game_point;

    Some(from.distance(to))
  }

  /// Finds the vertex on graph level `level` whose level point lies nearest `position` in level space, the first of
  /// equals; `None` when the level has none.
  pub fn find_nearest_on_level(&self, level: u8, position: Vec3) -> Option<GameVertexId> {
    self
      .list_on_level(level)
      .min_by(|(_, one), (_, other)| {
        one
          .level_point
          .distance_squared(position)
          .total_cmp(&other.level_point.distance_squared(position))
      })
      .map(|(id, _)| id)
  }

  /// Finds where a jump from vertex `from` to graph level `level` arrives, as xray16's `jump_to_level` picks it: the
  /// level's vertex nearest along the edges, searched to [`Self::ARRIVAL_RANGE`] of path, else the level's vertex
  /// whose game point lies nearest `from`'s. `from` itself where it stands on `level`; `None` when the level has no
  /// vertex or `from` is unknown.
  pub fn find_level_arrival(&self, from: GameVertexId, level: u8) -> Option<GameVertexId> {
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

  /// Lists each graph level an edge from `from`'s own level leads into within `range` of path from vertex `from`, with
  /// the path along the edges to the nearest such edge, as far as a level changer leading there, nearest first, in one
  /// search; empty where `from` is unknown. A level reached only through another is left out, as its changer stands on
  /// that other level.
  pub fn find_level_distances(&self, from: GameVertexId, range: f32) -> Vec<GameGraphLevelDistance> {
    let Some(own) = self.get_vertex(from).map(|vertex| vertex.level) else {
      return Vec::new();
    };
    let mut found: Vec<GameGraphLevelDistance> = Vec::new();

    // The search reaches vertices shortest path first, so each level is first found at its nearest edge.
    self.search_paths(from, range, |id, distance| {
      if self.get_vertex(id).is_none_or(|vertex| vertex.level != own) {
        return None;
      }

      for edge in self.get_edges(id) {
        if let Some(level) = self.get_vertex(edge.to).map(|vertex| vertex.level)
          && level != own
          && !found.iter().any(|known| known.level == level)
        {
          found.push(GameGraphLevelDistance { level, distance });
        }
      }

      None::<()>
    });

    found
  }

  /// Searches the edges outward from `from`, shortest path first (Dijkstra), for the first vertex on `level` within
  /// [`Self::ARRIVAL_RANGE`]; ties go to the lower id.
  fn find_nearest_by_path(&self, from: GameVertexId, level: u8) -> Option<GameVertexId> {
    self.search_paths(from, Self::ARRIVAL_RANGE, |id, _| {
      self
        .get_vertex(id)
        .is_some_and(|vertex| vertex.level == level)
        .then_some(id)
    })
  }

  /// Visits the vertices reached from `from` within `range` of path, shortest path first (Dijkstra), ties to the lower
  /// id, and returns what `visit` first finds of a vertex and its path.
  fn search_paths<T>(
    &self,
    from: GameVertexId,
    range: f32,
    mut visit: impl FnMut(GameVertexId, f32) -> Option<T>,
  ) -> Option<T> {
    let mut distances: Vec<f32> = vec![f32::INFINITY; self.vertices.len()];
    // Distances are never negative, so their bit patterns order as the values do.
    let mut open: BinaryHeap<Reverse<(u32, u16)>> = BinaryHeap::new();

    *distances.get_mut(from.get_index())? = 0.0;
    open.push(Reverse((0.0_f32.to_bits(), from.0)));

    while let Some(Reverse((bits, index))) = open.pop() {
      let distance: f32 = f32::from_bits(bits);
      let id: GameVertexId = GameVertexId(index);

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
        let through: f32 = distance + edge.distance.max(0.0);

        if let Some(known) = distances.get_mut(edge.to.get_index())
          && through < *known
        {
          *known = through;
          open.push(Reverse((through.to_bits(), edge.to.0)));
        }
      }
    }

    None
  }

  /// Lists the vertices on graph level `level` with their ids, in id order.
  fn list_on_level(&self, level: u8) -> impl Iterator<Item = (GameVertexId, &GameVertex)> {
    self
      .vertices
      .iter()
      .enumerate()
      .filter(move |(_, vertex)| vertex.level == level)
      .filter_map(|(index, vertex)| Some((GameVertexId(u16::try_from(index).ok()?), vertex)))
  }

  fn create_vertex(vertex: &GraphVertex, first_edge: u32) -> GameVertex {
    let point = |point: &xrf_math::Vector3d<f32>| Vec3::new(point.x, point.y, point.z);

    GameVertex {
      level: vertex.level_id,
      level_vertex: vertex.level_vertex_id,
      level_point: point(&vertex.level_point),
      game_point: point(&vertex.game_point),
      kind: [
        vertex.vertex_type.0,
        vertex.vertex_type.1,
        vertex.vertex_type.2,
        vertex.vertex_type.3,
      ],
      first_edge,
      edge_count: vertex.edges_count,
    }
  }
}
