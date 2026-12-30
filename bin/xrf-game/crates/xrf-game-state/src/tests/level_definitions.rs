//! World joined from the levels that definitions declare and the graph of each.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_error::XrfResult;
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::{GraphEdge, GraphVertexId, LevelGraph, LevelGraphVertex, WorldGraph};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::read_definitions;
use crate::spawn::game_definitions::GameDefinitions;

const LEVELS: &str = "\
[level.shore]
links.1 = { position = [90, 0, 0], level = cave, arrival = [1, 0, 0], distance = 25 }

[level.cave]
offset = 0, -100, 0
";

/// Returns the graph of any level: vertices at 0 and at 100 metres, without an edge.
fn read_graph(_: &str) -> XrfResult<LevelGraph> {
  Ok(LevelGraph {
    vertices: [0.0, 100.0]
      .map(|x| LevelGraphVertex {
        position: Vec3::new(x, 0.0, 0.0),
        kind: [0; 4],
        edges: Vec::new(),
      })
      .to_vec(),
  })
}

fn list_issues(text: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("levels.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  );

  GameDefinitions::read(&mut loader, None);
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn joins_the_levels_in_the_order_of_their_names_by_the_vertices_nearest_to_a_links_ends() {
  let graph: WorldGraph = read_definitions(LEVELS)
    .levels
    .create_graph(read_graph)
    .expect("the world joins");
  let names: Vec<&str> = graph.get_levels().iter().map(|level| level.name.as_str()).collect();

  assert_eq!(names, ["cave", "shore"]);
  assert_eq!(
    graph
      .get_vertex(GraphVertexId::of_index(1))
      .map(|vertex| vertex.game_point),
    Some(Vec3::new(100.0, -100.0, 0.0))
  );
  assert_eq!(graph.count_edges(), 1, "a link leads one way");
  assert_eq!(
    graph.get_edges(GraphVertexId::of_index(3)),
    [GraphEdge {
      to: GraphVertexId::of_index(0),
      distance: 25.0
    }]
  );
}

#[test]
fn refuses_a_world_without_a_level_and_a_link_to_a_level_without_a_vertex() {
  let refuse = |text: &str| -> String {
    read_definitions(text)
      .levels
      .create_graph(|name| match name {
        "cave" => Ok(LevelGraph::default()),
        _ => read_graph(name),
      })
      .expect_err("refused")
      .to_string()
  };

  assert!(refuse("").contains("the definitions declare no level"));
  assert!(refuse(LEVELS).contains("[level.shore] links.1 joins no vertex on 'cave'"));
}

#[test]
fn reports_a_link_to_the_level_itself_or_to_none_and_a_name_with_a_dot() {
  let issues: Vec<String> = list_issues(
    "[level.shore]\nlinks.1 = { position = [0, 0, 0], level = shore, arrival = [0, 0, 0], distance = 1 }\nlinks.2 = { \
     position = [0, 0, 0], level = shorr, arrival = [0, 0, 0], distance = 1 }\n[level.shore.cave]\n",
  );

  assert_eq!(issues.len(), 3, "{issues:?}");

  for expected in ["leads to the level itself", "shorr", "is no name of a level"] {
    assert!(
      issues.iter().any(|issue| issue.contains(expected)),
      "{expected}: {issues:?}"
    );
  }
}
