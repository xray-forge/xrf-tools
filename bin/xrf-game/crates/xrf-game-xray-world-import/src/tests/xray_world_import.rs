use uuid::Uuid;
use xray_spawn::{
  GameVertexId, GraphEdge as SpawnGraphEdge, GraphHeader, GraphLevel as SpawnGraphLevel,
  GraphVertex as SpawnGraphVertex, Patrol, PatrolLink, PatrolPoint, SpawnGraphsChunk, SpawnPatrolsChunk, U32Bytes,
};
use xrf_game_graph::{GamePatrol, GamePatrolLink, GraphEdge, GraphVertexId, WorldGraph};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::xray_world_import::XrayWorldImport;

fn vertex(level: u8, x: f32, edges: u8) -> SpawnGraphVertex {
  SpawnGraphVertex {
    level_point: Vector3d::new(x, 1.0, 0.0),
    game_point: Vector3d::new(x, 0.0, 5.0),
    level_id: level,
    level_vertex_id: 7,
    vertex_type: U32Bytes(1, 2, 3, 4),
    edges_offset: 0,
    level_points_offset: 0,
    edges_count: edges,
    level_points_count: 0,
  }
}

fn edge(to: u32, distance: f32) -> SpawnGraphEdge {
  SpawnGraphEdge {
    game_vertex_id: GameVertexId(to),
    distance,
  }
}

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
    levels: vec![SpawnGraphLevel {
      name: String::from("shore"),
      offset: Vector3d::ZERO,
      id: 1,
      section: String::from("level_shore"),
      guid: Uuid::nil(),
    }],
    vertices: vec![vertex(1, 0.0, 1), vertex(1, 30.0, 2), vertex(1, 70.0, 1)],
    edges: vec![edge(1, 31.5), edge(2, 42.0), edge(0, 31.5), edge(1, 42.0)],
    points: Vec::new(),
    cross_tables: Vec::new(),
  };

  graphs.derive_layout().expect("the test graph lays out");
  graphs
}

fn point(name: &str, x: f32) -> PatrolPoint {
  PatrolPoint {
    name: String::from(name),
    position: Vector3d::new(x, 2.0, 3.0),
    flags: 0,
    level_vertex_id: 40,
    game_vertex_id: GameVertexId(7),
  }
}

fn import_patrol(points: Vec<PatrolPoint>, links: Vec<PatrolLink>) -> GamePatrol {
  XrayWorldImport::create_patrols(&SpawnPatrolsChunk {
    patrols: vec![Patrol {
      name: String::from("walk"),
      points,
      links,
    }],
  })
  .expect("the patrols read")
  .get("walk")
  .expect("the patrol by its name")
  .clone()
}

#[test]
fn keeps_the_graphs_levels_vertices_and_edges_in_the_files_order() {
  let graph: WorldGraph = XrayWorldImport::create_graph(&graphs()).expect("the graph reads");
  let middle = graph.get_vertex(GraphVertexId::of_index(1)).expect("the middle vertex");

  assert_eq!(graph.len(), 3);
  assert_eq!(
    graph.find_level("shore").map(|level| level.section.as_str()),
    Some("level_shore")
  );
  assert_eq!(Some(middle.level), graph.find_level("shore").map(|level| level.id));
  assert_eq!(middle.level_point, Vec3::new(30.0, 1.0, 0.0));
  assert_eq!(middle.game_point, Vec3::new(30.0, 0.0, 5.0));
  assert_eq!(middle.kind, [1, 2, 3, 4]);
  assert_eq!(
    graph.get_edges(GraphVertexId::of_index(1)),
    [
      GraphEdge {
        to: GraphVertexId::of_index(2),
        distance: 42.0
      },
      GraphEdge {
        to: GraphVertexId::of_index(0),
        distance: 31.5
      }
    ]
  );
}

#[test]
fn refuses_edges_off_the_edge_table() {
  let mut graphs: SpawnGraphsChunk = graphs();

  graphs.vertices[2].edges_offset += 1;

  let error: String = XrayWorldImport::create_graph(&graphs).expect_err("refused").to_string();

  assert!(error.contains("Game vertex 2"), "{error}");
}

#[test]
fn refuses_levels_that_share_an_id_and_a_vertex_on_no_level() {
  let mut shared: SpawnGraphsChunk = graphs();

  shared.levels.push(SpawnGraphLevel {
    name: String::from("hilltop"),
    ..shared.levels[0].clone()
  });

  let error: String = XrayWorldImport::create_graph(&shared).expect_err("refused").to_string();

  assert!(error.contains("'hilltop' shares its id 1"), "{error}");

  let mut stray: SpawnGraphsChunk = graphs();

  stray.vertices[1].level_id = 9;

  let error: String = XrayWorldImport::create_graph(&stray).expect_err("refused").to_string();

  assert!(error.contains("Game vertex 1 lies on level 9"), "{error}");
}

#[test]
fn keeps_a_patrols_points_in_order_and_each_points_weighted_links() {
  let patrol: GamePatrol = import_patrol(
    vec![point("wp00", 1.0), point("wp01", 5.0), point("wp02", 9.0)],
    vec![
      PatrolLink {
        index: 0,
        links: vec![(1, 1.0), (2, 0.5)],
      },
      PatrolLink {
        index: 2,
        links: vec![(0, 1.0)],
      },
    ],
  );

  assert_eq!(patrol.get_points().len(), 3);
  assert_eq!(patrol.get_points()[1].name, "wp01");
  assert_eq!(patrol.get_points()[1].position, Vec3::new(5.0, 2.0, 3.0));
  assert_eq!(patrol.get_points()[1].game_vertex, Some(GraphVertexId::of_index(7)));
  assert_eq!(
    patrol.get_links(0),
    [
      GamePatrolLink { to: 1, weight: 1.0 },
      GamePatrolLink { to: 2, weight: 0.5 }
    ]
  );
  assert!(patrol.get_links(1).is_empty(), "a dead end");
  assert_eq!(patrol.get_links(2), [GamePatrolLink { to: 0, weight: 1.0 }]);
}

#[test]
fn names_no_vertex_for_a_point_off_the_graph() {
  let patrol: GamePatrol = import_patrol(
    vec![PatrolPoint {
      game_vertex_id: GameVertexId::NONE,
      ..point("wp00", 1.0)
    }],
    Vec::new(),
  );

  assert_eq!(patrol.get_points()[0].game_vertex, None);
}
