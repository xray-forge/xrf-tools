use xrf_game_serialization::StateKeySpace;
use xrf_math::glam::Vec3;

use crate::graph::graph_vertex::GraphVertex;
use crate::graph::graph_vertex_id::GraphVertexId;
use crate::graph::level_graph::LevelGraph;
use crate::graph::level_graph_edge::LevelGraphEdge;
use crate::graph::level_graph_vertex::LevelGraphVertex;
use crate::graph::level_id::LevelId;
use crate::graph::world_graph::WorldGraph;
use crate::graph::world_graph_builder::WorldGraphBuilder;

const OFFSET: Vec3 = Vec3::new(1000.0, 0.0, 500.0);

/// Creates a graph of two vertices 30 metres apart, joined both ways.
fn pair() -> LevelGraph {
  let vertex = |x: f32, to: u32| LevelGraphVertex {
    position: Vec3::new(x, 1.0, 0.0),
    kind: [1, 2, 3, 4],
    edges: vec![LevelGraphEdge { to, distance: 31.5 }],
  };

  LevelGraph {
    vertices: vec![vertex(0.0, 1), vertex(30.0, 0)],
  }
}

#[test]
fn reads_back_the_graph_of_a_file_and_refuses_bytes_that_are_none() {
  let bytes: Vec<u8> = pair().encode().expect("the graph encodes");

  assert_eq!(LevelGraph::decode(&bytes).expect("the graph decodes"), pair());
  assert!(LevelGraph::decode(&bytes[..bytes.len() - 1]).is_err());
  assert!(LevelGraph::decode(b"no graph").is_err());
}

#[test]
fn joins_levels_graphs_counting_each_ones_vertices_on() {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();
  let shore: LevelId = builder.add_level_graph("shore", Vec3::ZERO, &pair()).expect("added");
  let hilltop: LevelId = builder.add_level_graph("hilltop", OFFSET, &pair()).expect("added");

  assert_eq!(
    builder.find_nearest_on_level(hilltop, Vec3::new(20.0, 0.0, 0.0)),
    Some(GraphVertexId::of_index(3))
  );
  assert_eq!(builder.find_nearest_on_level(LevelId::new(2, "cave"), Vec3::ZERO), None);

  let graph: WorldGraph = builder.build().expect("the graphs join");
  let vertex: &GraphVertex = graph.get_vertex(GraphVertexId::of_index(3)).expect("the last vertex");

  assert_eq!(graph.find_level("shore").map(|level| level.id), Some(shore));
  assert_eq!((graph.len(), graph.count_edges()), (4, 4));
  assert_eq!(vertex.level, hilltop);
  assert_eq!(vertex.game_point, vertex.level_point + OFFSET);
  assert_eq!(
    graph.get_edges(GraphVertexId::of_index(3))[0].to,
    GraphVertexId::of_index(2)
  );
}

#[test]
fn refuses_an_edge_past_its_levels_vertices_even_when_another_level_has_them() {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();
  let mut graph: LevelGraph = pair();

  graph.vertices[0].edges[0].to = 2;

  let refusal: String = builder
    .add_level_graph("shore", Vec3::ZERO, &graph)
    .expect_err("refused")
    .to_string();

  assert!(
    refusal.contains("The graph of level 'shore' has an edge from vertex 0 to 2, past its 2 vertices"),
    "{refusal}"
  );
}

#[test]
fn fingerprints_the_whole_world_by_its_levels_and_their_graphs() {
  let build = |names: &[&str]| -> u64 {
    let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

    for name in names {
      builder.add_level_graph(name, Vec3::ZERO, &pair()).expect("added");
    }

    let graph: WorldGraph = builder.build().expect("the graphs join");

    assert!(graph.find_fingerprint(0).is_some());
    graph.get_fingerprint()
  };

  assert_eq!(build(&["shore", "cave"]), build(&["shore", "cave"]));
  assert_ne!(build(&["shore", "cave"]), build(&["shore"]));
  assert_ne!(build(&["shore", "cave"]), build(&["shore", "hilltop"]));
}
