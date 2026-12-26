use std::cmp::Ordering;

use xrf_chunk::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_spawn::GraphCrossTableCell;

use crate::graph::spawn_game_edge::SpawnGameEdge;
use crate::graph::spawn_graph_point::SpawnGraphPoint;
use crate::graph::spawn_path_distance::SpawnPathDistance;
use crate::map::spawn_ai_map::SpawnAiMap;

/// Game graph of one level, `CGameGraphBuilder::build_graph`, with one vertex per graph point.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnLevelGameGraph {
  /// Edges leaving each vertex, in xrAI's order.
  pub edges: Vec<Vec<SpawnGameEdge>>,
}

/// A pair of joined vertices with the lower weight of its two edges (`create_tripples`).
struct SpawnEdgePair {
  weight: f32,
  from: u16,
  to: u16,
}

impl SpawnLevelGameGraph {
  /// Builds the graph: joins vertices whose cross table regions touch (`fill_neighbours`), weighs each edge with
  /// `SpawnPathDistance`, then drops the longest edge of each triangle (`optimize_graph`).
  ///
  /// # Errors
  ///
  /// Returns an error when no path joins two neighbouring vertices, a vertex would have more than 255 edges, or the
  /// level has more graph points than vertex ids.
  pub fn build(map: &SpawnAiMap, points: &[SpawnGraphPoint], cells: &[GraphCrossTableCell]) -> XrfResult<Self> {
    let mut distance: SpawnPathDistance<'_> = SpawnPathDistance::new(map);
    let mut marks: Vec<u32> = vec![u32::MAX; map.get_node_count()];
    let mut edges: Vec<Vec<SpawnGameEdge>> = Vec::with_capacity(points.len());

    for (vertex, point) in points.iter().enumerate() {
      let vertex: u16 = u16::narrow(vertex, "A game vertex id")?;
      let neighbours: Vec<u16> = Self::find_neighbours(map, cells, &mut marks, vertex, point.node);

      if neighbours.len() > usize::from(u8::MAX) {
        return Err(XrfError::invalid(format!(
          "Graph point {} borders {} others, past the 255 edges a game vertex holds",
          point.name,
          neighbours.len()
        )));
      }

      edges.push(
        neighbours
          .into_iter()
          .map(|target| {
            Ok(SpawnGameEdge {
              target,
              distance: distance.measure(point, &points[target as usize])?,
            })
          })
          .collect::<XrfResult<_>>()?,
      );
    }

    let mut graph: Self = Self { edges };

    graph.drop_triangles();

    Ok(graph)
  }

  /// Finds the vertices whose regions touch the region of `vertex`, in the order a depth-first walk from `start` meets
  /// them.
  fn find_neighbours(
    map: &SpawnAiMap,
    cells: &[GraphCrossTableCell],
    marks: &mut [u32],
    vertex: u16,
    start: u32,
  ) -> Vec<u16> {
    let stamp: u32 = u32::from(vertex);
    let mut stack: Vec<u32> = vec![start];
    let mut neighbours: Vec<u16> = Vec::new();

    while let Some(node) = stack.pop() {
      marks[node as usize] = stamp;

      for next in map.get_neighbours(node) {
        if marks[next as usize] == stamp {
          continue;
        }

        let owner: u16 = cells[next as usize].game_vertex_id;

        if owner != vertex {
          if !neighbours.contains(&owner) {
            neighbours.push(owner);
          }

          continue;
        }

        stack.push(next);
      }
    }

    neighbours
  }

  fn find_edge(&self, from: u16, to: u16) -> Option<&SpawnGameEdge> {
    self.edges[from as usize].iter().find(|edge| edge.target == to)
  }

  fn remove_edge(&mut self, from: u16, to: u16) {
    self.edges[from as usize].retain(|edge| edge.target != to);
  }

  /// Drops both edges of a pair that forms a triangle with a third vertex, taking pairs longest first
  /// (`optimize_graph`).
  fn drop_triangles(&mut self) {
    let mut pairs: Vec<SpawnEdgePair> = Vec::new();

    // `build` checked that vertex ids fit in 16 bits.
    for (from, edges) in (0..=u16::MAX).zip(&self.edges) {
      for edge in edges {
        let back: Option<&SpawnGameEdge> = self.find_edge(edge.target, from);

        if edge.target < from && back.is_some() {
          continue;
        }

        pairs.push(SpawnEdgePair {
          weight: back.map_or(edge.distance, |back| edge.distance.min(back.distance)),
          from,
          to: edge.target,
        });
      }
    }

    // todo: xrAI sorts with MSVC's unstable `std::sort`; pairs of equal weight keep their order here, so results match
    // only when no two weights are equal.
    pairs.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(Ordering::Equal));

    for pair in pairs {
      let closes: bool = self.edges[pair.from as usize].iter().any(|edge| {
        edge.target != pair.to
          && (self.find_edge(pair.to, edge.target).is_some() || self.find_edge(edge.target, pair.to).is_some())
      });

      if closes {
        self.remove_edge(pair.from, pair.to);
        self.remove_edge(pair.to, pair.from);
      }
    }
  }
}
