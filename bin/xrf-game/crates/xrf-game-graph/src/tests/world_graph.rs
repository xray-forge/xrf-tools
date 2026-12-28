use std::sync::LazyLock;

use xrf_game_serialization::StateKeySpace;
use xrf_math::glam::Vec3;

use crate::graph::graph_edge::GraphEdge;
use crate::graph::graph_level_distance::GraphLevelDistance;
use crate::graph::graph_vertex::GraphVertex;
use crate::graph::graph_vertex_id::GraphVertexId;
use crate::graph::level_id::LevelId;
use crate::graph::world_graph::WorldGraph;
use crate::graph::world_graph_builder::WorldGraphBuilder;

static SHORE: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(0, "shore"));
static HILLTOP: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(1, "hilltop"));
static CAVE: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(2, "cave"));
/// Level that the test graphs lack.
static SWAMP: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(3, "swamp"));

fn vertex(level: LevelId, x: f32) -> GraphVertex {
  GraphVertex {
    level,
    level_point: Vec3::new(x, 1.0, 0.0),
    game_point: Vec3::new(x, 0.0, 0.0),
    kind: [1, 2, 3, 4],
  }
}

fn edge(to: u32, distance: f32) -> GraphEdge {
  GraphEdge {
    to: GraphVertexId::of_index(to),
    distance,
  }
}

/// Creates a builder of the shore, hilltop and cave with `vertices`, and each `(from, to, distance)` of `edges` one
/// way.
fn builder(vertices: &[GraphVertex], edges: &[(u32, u32, f32)]) -> WorldGraphBuilder {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

  for name in ["shore", "hilltop", "cave"] {
    builder.add_level(name, &format!("level_{name}"));
  }

  for vertex in vertices {
    builder.add_vertex(*vertex);
  }

  for (from, to, distance) in edges {
    builder.add_edge(GraphVertexId::of_index(*from), edge(*to, *distance));
  }

  builder
}

/// Creates three joined vertices on the shore, and one on the hilltop that no edge reaches.
fn lone_graph() -> WorldGraph {
  builder(
    &[
      vertex(*SHORE, 0.0),
      vertex(*SHORE, 30.0),
      vertex(*SHORE, 70.0),
      vertex(*HILLTOP, 900.0),
    ],
    &[(2, 1, 42.0), (1, 2, 42.0), (0, 1, 31.5), (1, 0, 31.5)],
  )
  .build()
  .expect("the test graph builds")
}

fn refuse(builder: WorldGraphBuilder) -> String {
  builder.build().expect_err("refused").to_string()
}

#[test]
fn groups_edges_by_vertex_in_the_order_added() {
  let graph: WorldGraph = lone_graph();

  assert_eq!(graph.len(), 4);
  assert_eq!(graph.count_edges(), 4);
  assert_eq!(graph.find_level("SHORE").map(|level| level.id), Some(*SHORE));
  assert_eq!(graph.get_edges(GraphVertexId::of_index(0)), [edge(1, 31.5)]);
  assert_eq!(
    graph.get_edges(GraphVertexId::of_index(1)),
    [edge(2, 42.0), edge(0, 31.5)]
  );
  assert_eq!(graph.get_edges(GraphVertexId::of_index(2)), [edge(1, 42.0)]);
  assert!(graph.get_edges(GraphVertexId::of_index(3)).is_empty(), "no edge out");
  assert!(
    graph.get_edges(GraphVertexId::of_index(9)).is_empty(),
    "an unknown vertex"
  );
}

#[test]
fn holds_more_edges_out_of_a_vertex_than_a_byte_counts() {
  let edges: Vec<(u32, u32, f32)> = (0..300).map(|index| (0, 1, index as f32)).collect();
  let graph: WorldGraph = builder(&[vertex(*SHORE, 0.0), vertex(*SHORE, 30.0)], &edges)
    .build()
    .expect("the graph builds");

  assert_eq!(graph.get_edges(GraphVertexId::of_index(0)).len(), 300);
}

#[test]
fn refuses_levels_that_share_a_name() {
  let mut builder: WorldGraphBuilder = builder(&[], &[]);

  builder.add_level("Shore", "level_shore");

  assert!(refuse(builder).contains("share a name"));
}

#[test]
fn fingerprints_each_level_by_its_own_vertices_and_the_edges_out_of_them() {
  let vertices: [GraphVertex; 3] = [vertex(*SHORE, 0.0), vertex(*SHORE, 30.0), vertex(*HILLTOP, 900.0)];
  let edges: [(u32, u32, f32); 2] = [(0, 1, 31.5), (2, 0, 60.0)];
  let list = |vertices: &[GraphVertex], edges: &[(u32, u32, f32)]| -> Vec<Option<u64>> {
    let graph: WorldGraph = builder(vertices, edges).build().expect("the graph builds");

    (0..3).map(|index| graph.find_fingerprint(index)).collect()
  };
  let known: Vec<Option<u64>> = list(&vertices, &edges);
  let moved: Vec<Option<u64>> = list(&[vertices[0], vertex(*SHORE, 31.0), vertices[2]], &edges);
  let longer: Vec<Option<u64>> = list(&vertices, &[edges[0], (2, 0, 61.0)]);

  assert_eq!(
    known,
    list(&vertices, &[edges[1], edges[0]]),
    "the order edges are added in"
  );
  assert_ne!(moved[0], known[0]);
  assert_eq!(moved[1..], known[1..]);
  assert_ne!(longer[1], known[1]);
  assert_eq!([longer[0], longer[2]], [known[0], known[2]]);
}

#[test]
fn refuses_a_vertex_on_no_level_or_at_no_finite_place() {
  assert!(refuse(builder(&[vertex(*SWAMP, 0.0)], &[])).contains("vertex 0 lies on level 3"));
  assert!(refuse(builder(&[vertex(*SHORE, f32::NAN)], &[])).contains("vertex 0 lies at no finite place"));
}

#[test]
fn refuses_an_edge_past_the_vertices_or_of_no_length() {
  let vertices: [GraphVertex; 2] = [vertex(*SHORE, 0.0), vertex(*SHORE, 30.0)];

  for (from, to) in [(0, 2), (2, 0)] {
    assert!(refuse(builder(&vertices, &[(from, to, 1.0)])).contains(&format!("edge {from} to {to} leaves")));
  }

  for distance in [-1.0, f32::NAN, f32::INFINITY] {
    assert!(refuse(builder(&vertices, &[(0, 1, distance)])).contains("edge 0 to 1 has length"));
  }
}

#[test]
fn measures_straight_lines_between_game_points() {
  let graph: WorldGraph = lone_graph();

  assert_eq!(
    graph.get_distance(GraphVertexId::of_index(0), GraphVertexId::of_index(2)),
    Some(70.0)
  );
  assert_eq!(
    graph.get_distance(GraphVertexId::of_index(3), GraphVertexId::of_index(0)),
    Some(900.0)
  );
  assert_eq!(
    graph.get_distance(GraphVertexId::of_index(0), GraphVertexId::of_index(4)),
    None
  );
}

/// Creates the shore, the hilltop and the cave joined in a line, the first two by an edge of `crossing` metres.
fn joined_graph(crossing: f32) -> WorldGraph {
  builder(
    &[
      vertex(*SHORE, 0.0),
      vertex(*SHORE, 30.0),
      vertex(*SHORE, 70.0),
      vertex(*HILLTOP, 900.0),
      vertex(*HILLTOP, 2000.0),
      vertex(*CAVE, 2100.0),
    ],
    &[
      (0, 1, 31.5),
      (1, 0, 31.5),
      (1, 2, 42.0),
      (2, 1, 42.0),
      (2, 4, crossing),
      (4, 2, crossing),
      (4, 5, 10.0),
      (5, 4, 10.0),
    ],
  )
  .build()
  .expect("the test graph builds")
}

#[test]
fn arrives_on_a_level_where_the_edges_lead_first_else_nearest_in_straight_line() {
  let joined: WorldGraph = joined_graph(50.0);

  // Already on the level, so it stays where it is.
  assert_eq!(
    joined.find_level_arrival(GraphVertexId::of_index(1), *SHORE),
    Some(GraphVertexId::of_index(1))
  );
  // It follows the edges, although another vertex of the level is nearer in a straight line.
  assert_eq!(
    joined.find_level_arrival(GraphVertexId::of_index(0), *HILLTOP),
    Some(GraphVertexId::of_index(4))
  );

  // With a path beyond the search's range, or none at all, it takes the nearest game point.
  let far: WorldGraph = joined_graph(WorldGraph::ARRIVAL_RANGE + 1.0);
  let lone: WorldGraph = lone_graph();

  assert_eq!(
    far.find_level_arrival(GraphVertexId::of_index(0), *HILLTOP),
    Some(GraphVertexId::of_index(3))
  );
  assert_eq!(
    lone.find_level_arrival(GraphVertexId::of_index(0), *HILLTOP),
    Some(GraphVertexId::of_index(3))
  );
  assert_eq!(
    lone.find_level_arrival(GraphVertexId::of_index(0), *SWAMP),
    None,
    "a level of no vertex"
  );
  assert_eq!(
    lone.find_level_arrival(GraphVertexId::of_index(40), *SHORE),
    None,
    "an unknown start"
  );
}

// The path ends at the last vertex before the crossing, whatever the crossing's length.
#[test]
fn measures_the_path_to_the_nearest_edge_into_each_level_in_reach() {
  let joined: WorldGraph = joined_graph(500.0);

  assert_eq!(
    joined.find_level_distances(GraphVertexId::of_index(0), 3000.0),
    vec![GraphLevelDistance {
      level: *HILLTOP,
      distance: 73.5
    }],
    "a level reached only through another left out"
  );
  assert_eq!(
    joined.find_level_distances(GraphVertexId::of_index(2), 300.0),
    vec![GraphLevelDistance {
      level: *HILLTOP,
      distance: 0.0
    }],
    "beside the crossing"
  );
  assert_eq!(
    joined.find_level_distances(GraphVertexId::of_index(4), 300.0),
    vec![
      GraphLevelDistance {
        level: *SHORE,
        distance: 0.0
      },
      GraphLevelDistance {
        level: *CAVE,
        distance: 0.0
      }
    ],
    "from the other side, its own level left out"
  );
  assert_eq!(
    joined.find_level_distances(GraphVertexId::of_index(0), 50.0),
    Vec::new(),
    "past the range"
  );
  assert_eq!(
    joined.find_level_distances(GraphVertexId::of_index(3), 300.0),
    Vec::new(),
    "no edge out"
  );
  assert_eq!(
    joined.find_level_distances(GraphVertexId::of_index(40), 300.0),
    Vec::new(),
    "an unknown start"
  );
}

#[test]
fn finds_the_vertex_nearest_a_level_position_on_that_level_alone() {
  let graph: WorldGraph = lone_graph();

  assert_eq!(
    graph.find_nearest_on_level(*SHORE, Vec3::new(45.0, 0.0, 0.0)),
    Some(GraphVertexId::of_index(1))
  );
  assert_eq!(
    graph.find_nearest_on_level(*HILLTOP, Vec3::ZERO),
    Some(GraphVertexId::of_index(3)),
    "however far"
  );
  assert_eq!(graph.find_nearest_on_level(*SWAMP, Vec3::ZERO), None);
}
