//! World read from the files of a tree: its graph and what each level contains.

use std::path::PathBuf;

use xrf_game_graph::{GraphLevel, LevelGraph, LevelGraphVertex};
use xrf_game_state::GameDefinitions;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;
use crate::load::opening::game_world_files::GameWorldFiles;

#[test]
fn gives_each_level_of_the_graph_the_patrols_of_its_own_files() {
  let graph: Vec<u8> = LevelGraph {
    vertices: vec![LevelGraphVertex {
      position: Vec3::ZERO,
      kind: [0; 4],
      edges: Vec::new(),
    }],
  }
  .encode()
  .expect("the graph writes");
  let root: PathBuf = GeneratedTree::fill(
    "game/world-files",
    &[
      ("definitions/levels/cave.graph", graph.as_slice()),
      ("definitions/levels/hilltop.graph", &graph),
      (
        "definitions/levels/hilltop/patrols.ltx",
        b"[patrol.hilltop.high]\npoints.1.position = 0, 0, 0\n",
      ),
      ("definitions/levels/shore.graph", &graph),
      (
        "definitions/levels/shore/patrols.ltx",
        b"[patrol.shore.low]\npoints.1.position = 0, 0, 0\n",
      ),
    ],
  )
  .expect("the tree is written");
  let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
  let definitions: GameDefinitions = read_definitions("[level.cave]\n[level.hilltop]\n[level.shore]\n");
  let world: GameWorldFiles = create_test_pool(2)
    .install(|| GameWorldFiles::read(&tree, &definitions))
    .expect("the world reads");
  let patrols: Vec<(&str, Vec<&str>)> = world
    .graph
    .get_levels()
    .iter()
    .map(|level: &GraphLevel| {
      let names: Vec<&str> = world.contents[&level.id].patrols.iter().map(|(name, _)| name).collect();

      (level.name.as_str(), names)
    })
    .collect();

  assert_eq!(
    patrols,
    [("cave", vec![]), ("hilltop", vec!["high"]), ("shore", vec!["low"])]
  );
}
