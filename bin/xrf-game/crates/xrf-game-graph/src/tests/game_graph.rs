use uuid::Uuid;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_spawn::{GraphEdge, GraphHeader, GraphLevel, GraphVertex, SpawnGraphsChunk, U32Bytes};

use crate::GameGraphLevelDistance;
use crate::graph::game_graph::GameGraph;
use crate::id::game_vertex_id::GameVertexId;

/// Creates a vertex on `level` at game point `x` with `edges` edges.
fn vertex(level: u8, x: f32, edges: u8) -> GraphVertex {
  GraphVertex {
    level_point: Vector3d::new(x, 1.0, 0.0),
    game_point: Vector3d::new(x, 0.0, 0.0),
    level_id: level,
    level_vertex_id: 7,
    vertex_type: U32Bytes(1, 2, 3, 4),
    edges_offset: 0,
    level_points_offset: 0,
    edges_count: edges,
    level_points_count: 0,
  }
}

fn edge(to: u16, distance: f32) -> GraphEdge {
  GraphEdge {
    game_vertex_id: to,
    distance,
  }
}

fn level(id: u8, name: &str) -> GraphLevel {
  GraphLevel {
    name: String::from(name),
    offset: Vector3d::new(0.0, 0.0, 0.0),
    id,
    section: format!("level_{name}"),
    guid: Uuid::nil(),
  }
}

/// Creates three linked vertices in a line on `zaton` and a lone one on `jupiter`.
fn graphs() -> SpawnGraphsChunk {
  let mut graphs: SpawnGraphsChunk = SpawnGraphsChunk {
    header: GraphHeader {
      version: 10,
      vertices_count: 0,
      edges_count: 0,
      points_count: 0,
      guid: Uuid::nil(),
      levels_count: 0,
    },
    levels: vec![level(1, "zaton"), level(2, "jupiter")],
    vertices: vec![
      vertex(1, 0.0, 1),
      vertex(1, 30.0, 2),
      vertex(1, 70.0, 1),
      vertex(2, 900.0, 0),
    ],
    edges: vec![edge(1, 31.5), edge(0, 31.5), edge(2, 42.0), edge(1, 42.0)],
    points: Vec::new(),
    cross_tables: Vec::new(),
  };

  graphs.derive_layout().expect("the test graph lays out");
  graphs
}

#[test]
fn reads_vertices_edges_and_levels_from_the_spawns_graph() {
  let graph: GameGraph = GameGraph::of_spawn(&graphs()).expect("the graph reads");

  assert_eq!(graph.len(), 4);
  assert_eq!(graph.count_edges(), 4);
  assert_eq!(graph.find_level("ZATON").map(|level| level.id), Some(1));
  assert_eq!(
    graph.find_level("jupiter").map(|level| level.section.as_str()),
    Some("level_jupiter")
  );

  let middle = graph.get_vertex(GameVertexId(1)).expect("the middle vertex");

  assert_eq!(middle.level, 1);
  assert_eq!(middle.level_vertex, 7);
  assert_eq!(middle.level_point, Vec3::new(30.0, 1.0, 0.0));
  assert_eq!(middle.kind, [1, 2, 3, 4]);

  let targets = |id: u16| {
    graph
      .get_edges(GameVertexId(id))
      .iter()
      .map(|edge| edge.to.0)
      .collect::<Vec<u16>>()
  };

  assert_eq!(targets(0), vec![1]);
  assert_eq!(targets(1), vec![0, 2]);
  assert_eq!(targets(2), vec![1]);
  assert_eq!(targets(3), Vec::<u16>::new());
  assert_eq!(targets(9), Vec::<u16>::new());
  assert_eq!(graph.get_edges(GameVertexId(1))[1].distance, 42.0);
}

#[test]
fn measures_straight_lines_between_game_points() {
  let graph: GameGraph = GameGraph::of_spawn(&graphs()).expect("the graph reads");

  assert_eq!(graph.get_distance(GameVertexId(0), GameVertexId(2)), Some(70.0));
  assert_eq!(graph.get_distance(GameVertexId(3), GameVertexId(0)), Some(900.0));
  assert_eq!(graph.get_distance(GameVertexId(0), GameVertexId(4)), None);
}

/// Creates `graphs()` with a far `jupiter` vertex 4 joined to `zaton`'s end by an edge `crossing` long, past the lone
/// one at 900 m in straight line.
fn joined_graphs(crossing: f32) -> SpawnGraphsChunk {
  let mut graphs: SpawnGraphsChunk = graphs();

  graphs.vertices = vec![
    vertex(1, 0.0, 1),
    vertex(1, 30.0, 2),
    vertex(1, 70.0, 2),
    vertex(2, 900.0, 0),
    vertex(2, 2000.0, 2),
    vertex(3, 2100.0, 1),
  ];
  graphs.edges = vec![
    edge(1, 31.5),
    edge(0, 31.5),
    edge(2, 42.0),
    edge(1, 42.0),
    edge(4, crossing),
    edge(2, crossing),
    edge(5, 10.0),
    edge(4, 10.0),
  ];
  graphs.derive_layout().expect("the test graph lays out");
  graphs
}

#[test]
fn arrives_on_a_level_where_the_edges_lead_first_else_nearest_in_straight_line() {
  let joined: GameGraph = GameGraph::of_spawn(&joined_graphs(50.0)).expect("the graph reads");

  // Already on the level: where it stands.
  assert_eq!(joined.find_level_arrival(GameVertexId(1), 1), Some(GameVertexId(1)));
  // Along the edges, though another of the level's vertices lies nearer in straight line.
  assert_eq!(joined.find_level_arrival(GameVertexId(0), 2), Some(GameVertexId(4)));

  // A path past the search's range, or none at all, falls back to the nearest game point.
  let far: GameGraph = GameGraph::of_spawn(&joined_graphs(GameGraph::ARRIVAL_RANGE + 1.0)).expect("the graph reads");
  let lone: GameGraph = GameGraph::of_spawn(&graphs()).expect("the graph reads");

  assert_eq!(far.find_level_arrival(GameVertexId(0), 2), Some(GameVertexId(3)));
  assert_eq!(lone.find_level_arrival(GameVertexId(0), 2), Some(GameVertexId(3)));
  assert_eq!(
    lone.find_level_arrival(GameVertexId(0), 9),
    None,
    "a level of no vertex"
  );
  assert_eq!(lone.find_level_arrival(GameVertexId(40), 1), None, "an unknown start");
}

// The path runs to the last vertex before the crossing, whatever the crossing's own length.
#[test]
fn measures_the_path_to_the_nearest_edge_into_each_level_in_reach() {
  let joined: GameGraph = GameGraph::of_spawn(&joined_graphs(500.0)).expect("the graph reads");

  assert_eq!(
    joined.find_level_distances(GameVertexId(0), 3000.0),
    vec![GameGraphLevelDistance {
      level: 2,
      distance: 73.5
    }],
    "a level reached only through another left out"
  );
  assert_eq!(
    joined.find_level_distances(GameVertexId(2), 300.0),
    vec![GameGraphLevelDistance {
      level: 2,
      distance: 0.0
    }],
    "beside the crossing"
  );
  assert_eq!(
    joined.find_level_distances(GameVertexId(4), 300.0),
    vec![
      GameGraphLevelDistance {
        level: 1,
        distance: 0.0
      },
      GameGraphLevelDistance {
        level: 3,
        distance: 0.0
      }
    ],
    "from the other side, its own level left out"
  );
  assert_eq!(
    joined.find_level_distances(GameVertexId(0), 50.0),
    Vec::new(),
    "past the range"
  );
  assert_eq!(
    joined.find_level_distances(GameVertexId(3), 300.0),
    Vec::new(),
    "no edge out"
  );
  assert_eq!(
    joined.find_level_distances(GameVertexId(40), 300.0),
    Vec::new(),
    "an unknown start"
  );
}

#[test]
fn finds_the_vertex_nearest_a_level_position_on_that_level_alone() {
  let graph: GameGraph = GameGraph::of_spawn(&graphs()).expect("the graph reads");

  assert_eq!(
    graph.find_nearest_on_level(1, Vec3::new(45.0, 0.0, 0.0)),
    Some(GameVertexId(1))
  );
  assert_eq!(
    graph.find_nearest_on_level(2, Vec3::ZERO),
    Some(GameVertexId(3)),
    "however far"
  );
  assert_eq!(graph.find_nearest_on_level(9, Vec3::ZERO), None);
}

#[test]
fn refuses_edges_off_the_edge_table() {
  let mut graphs: SpawnGraphsChunk = graphs();

  graphs.vertices[2].edges_offset += 1;

  let error: String = GameGraph::of_spawn(&graphs).expect_err("refused").to_string();

  assert!(error.contains("Game vertex 2"), "{error}");
}
