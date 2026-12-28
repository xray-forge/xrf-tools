use xrf_error::{XrfError, XrfResult};

use crate::graph::graph_edge::GraphEdge;
use crate::graph::graph_level::GraphLevel;
use crate::graph::graph_vertex::GraphVertex;
use crate::graph::graph_vertex_id::GraphVertexId;
use crate::graph::world_graph::WorldGraph;

/// Builder of a [`WorldGraph`], whatever its source: an imported file, a generated world or a test.
///
/// Vertices are numbered from 0 in the order added. Edges are added in any order, and those out of one vertex keep the
/// order they were added in.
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
  pub fn add_level(&mut self, level: GraphLevel) {
    self.levels.push(level);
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
  /// Returns an error naming the first level that shares its id or name with another, vertex on no level or at no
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
        .find(|other| other.id == level.id || other.name.eq_ignore_ascii_case(&level.name))
      {
        return Err(XrfError::invalid(format!(
          "Graph levels '{}' ({}) and '{}' ({}) share an id or a name",
          other.name, other.id, level.name, level.id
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
      levels,
      vertices,
      edges: edges.into_iter().map(|added| added.edge).collect(),
      edge_ends,
    })
  }

  fn check_vertex(index: usize, vertex: &GraphVertex, levels: &[GraphLevel]) -> XrfResult {
    if !levels.iter().any(|level| level.id == vertex.level) {
      return Err(XrfError::invalid(format!(
        "Graph vertex {index} lies on level {}, which the graph lacks",
        vertex.level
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
