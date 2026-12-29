use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::StateHasher;
use xrf_math::glam::Vec3;

use crate::graph::graph_edge::GraphEdge;
use crate::graph::graph_level::GraphLevel;
use crate::graph::graph_vertex::GraphVertex;
use crate::graph::graph_vertex_id::GraphVertexId;
use crate::graph::level_graph::LevelGraph;
use crate::graph::level_id::LevelId;
use crate::graph::world_graph::WorldGraph;

/// Builder of a [`WorldGraph`], whatever its source: an imported file, a generated world or a test.
///
/// Levels and vertices are numbered from 0 in the order added. Edges are added in any order, and those out of one
/// vertex keep the order they were added in.
#[derive(Clone, Debug, Default)]
pub struct WorldGraphBuilder {
  levels: Vec<GraphLevel>,
  vertices: Vec<GraphVertex>,
  edges: Vec<AddedEdge>,
}

/// Edge with the vertex it leaves, until edges are grouped by vertex.
#[derive(Clone, Copy, Debug)]
struct AddedEdge {
  from: GraphVertexId,
  edge: GraphEdge,
}

impl WorldGraphBuilder {
  /// Adds the level `name` without a vertex and returns its id.
  pub fn add_level(&mut self, name: &str) -> LevelId {
    let id: LevelId = LevelId::new(self.levels.len() as u32, name);

    self.levels.push(GraphLevel {
      id,
      name: String::from(name),
    });

    id
  }

  /// Adds the level `name` with the vertices and edges of its `graph`, and returns its id. `offset` is the place of the
  /// level's origin in the combined game space.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an edge to a vertex that `graph` lacks.
  pub fn add_level_graph(&mut self, name: &str, offset: Vec3, graph: &LevelGraph) -> XrfResult<LevelId> {
    let level: LevelId = self.add_level(name);
    let first: u32 = self.vertices.len() as u32;

    for (index, vertex) in (first..).zip(&graph.vertices) {
      self.add_vertex(GraphVertex {
        level,
        level_point: vertex.position,
        game_point: vertex.position + offset,
        kind: vertex.kind,
      });

      for edge in &vertex.edges {
        // Counted on, it would name a vertex of the next level.
        if edge.to as usize >= graph.vertices.len() {
          return Err(XrfError::invalid(format!(
            "The graph of level '{name}' has an edge from vertex {} to {}, past its {} vertices",
            index - first,
            edge.to,
            graph.vertices.len()
          )));
        }

        self.add_edge(
          GraphVertexId::of_index(index),
          GraphEdge {
            to: GraphVertexId::of_index(first + edge.to),
            distance: edge.distance,
          },
        );
      }
    }

    Ok(level)
  }

  /// Returns the added vertex of `level` nearest to `position` in level space, the first of equals, or `None` when the
  /// level has none.
  pub fn find_nearest_on_level(&self, level: LevelId, position: Vec3) -> Option<GraphVertexId> {
    GraphVertex::find_nearest(
      (0..)
        .map(GraphVertexId::of_index)
        .zip(&self.vertices)
        .filter(|(_, vertex)| vertex.level == level),
      position,
    )
  }

  pub fn add_vertex(&mut self, vertex: GraphVertex) {
    self.vertices.push(vertex);
  }

  /// Adds a one-way edge out of vertex `from`.
  pub fn add_edge(&mut self, from: GraphVertexId, edge: GraphEdge) {
    self.edges.push(AddedEdge { from, edge });
  }

  /// Checks what was added and builds the graph.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first level that shares its name with another, vertex on no level or at no
  /// finite place, or edge that joins no vertex or has no finite length from 0; or when 32-bit ids do not count them
  /// all.
  pub fn build(self) -> XrfResult<WorldGraph> {
    let Self {
      levels,
      vertices,
      mut edges,
    } = self;

    for (index, level) in levels.iter().enumerate() {
      if let Some(other) = levels[..index]
        .iter()
        .find(|other| other.name.eq_ignore_ascii_case(&level.name))
      {
        return Err(XrfError::invalid(format!(
          "Graph levels '{}' and '{}' share a name",
          other.name, level.name
        )));
      }
    }

    for (index, vertex) in vertices.iter().enumerate() {
      Self::check_vertex(index, vertex, &levels)?;
    }

    for added in &edges {
      Self::check_edge(added, vertices.len())?;
    }

    if u32::try_from(vertices.len()).is_err() || u32::try_from(edges.len()).is_err() {
      return Err(XrfError::invalid(format!(
        "The world graph's {} vertices and {} edges pass what 32-bit ids count",
        vertices.len(),
        edges.len()
      )));
    }

    let mut level_vertices: Vec<Vec<GraphVertexId>> = vec![Vec::new(); levels.len()];

    for (index, vertex) in (0..).zip(&vertices) {
      level_vertices[vertex.level.get_index()].push(GraphVertexId::of_index(index));
    }

    // The sort is stable, so a vertex's edges keep their order.
    edges.sort_by_key(|added| added.from);

    let mut edge_ends: Vec<u32> = vec![0; vertices.len()];

    for added in &edges {
      edge_ends[added.from.get_index()] += 1;
    }

    let mut end: u32 = 0;

    for count in &mut edge_ends {
      end += *count;
      *count = end;
    }

    Ok(WorldGraph {
      fingerprints: Self::list_fingerprints(&levels, &vertices, &edges),
      levels,
      vertices,
      level_vertices,
      edges: edges.into_iter().map(|added| added.edge).collect(),
      edge_ends,
    })
  }

  /// Returns the fingerprint of each level: a hash of its vertices with their ids, and of the edges out of them.
  ///
  /// `edges` must be grouped by vertex, so the order they were added in changes nothing between vertices.
  fn list_fingerprints(levels: &[GraphLevel], vertices: &[GraphVertex], edges: &[AddedEdge]) -> Vec<u64> {
    let mut hashers: Vec<StateHasher> = vec![StateHasher::default(); levels.len()];

    for (index, vertex) in (0_u32..).zip(vertices) {
      let hasher: &mut StateHasher = &mut hashers[vertex.level.get_index()];

      hasher.write_value(&index);
      hasher.write_value(&vertex.level_point);
      hasher.write_value(&vertex.game_point);
      hasher.write_value(&vertex.kind);
    }

    for AddedEdge { from, edge } in edges {
      let hasher: &mut StateHasher = &mut hashers[vertices[from.get_index()].level.get_index()];

      hasher.write_value(from);
      hasher.write_value(&edge.to);
      hasher.write_value(&edge.distance);
    }

    hashers.iter().map(StateHasher::get_hash).collect()
  }

  fn check_vertex(index: usize, vertex: &GraphVertex, levels: &[GraphLevel]) -> XrfResult {
    if levels.get(vertex.level.get_index()).map(|level| level.id) != Some(vertex.level) {
      return Err(XrfError::invalid(format!(
        "Graph vertex {index} lies on level {}, which the graph lacks",
        vertex.level.get_index()
      )));
    }

    if !vertex.level_point.is_finite() || !vertex.game_point.is_finite() {
      return Err(XrfError::invalid(format!(
        "Graph vertex {index} lies at no finite place"
      )));
    }

    Ok(())
  }

  fn check_edge(added: &AddedEdge, vertices: usize) -> XrfResult {
    let AddedEdge {
      from,
      edge: GraphEdge { to, distance },
    } = added;

    if from.get_index() >= vertices || to.get_index() >= vertices {
      return Err(XrfError::invalid(format!(
        "Graph edge {from} to {to} leaves the graph's {vertices} vertices"
      )));
    }

    if !distance.is_finite() || *distance < 0.0 {
      return Err(XrfError::invalid(format!(
        "Graph edge {from} to {to} has length {distance}, not a finite one from 0"
      )));
    }

    Ok(())
  }
}
