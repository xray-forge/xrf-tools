//! World read from the files of a tree: its graph and what each level contains.

use std::path::PathBuf;

use xrf_game_graph::{GraphLevel, LevelGraph, LevelGraphVertex};
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::{GameDefinitions, LevelContents};
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;
use crate::load::opening::game_world_files::GameWorldFiles;

#[test]
fn gives_each_level_of_the_graph_the_patrols_and_objects_of_its_own_files() {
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
      (
        "definitions/levels/shore/placements.ltx",
        b"[placement.shore.stairs]\nentity = stairs\nposition = 0, 0, 0\nladder.size = 1, 4, 0.5\n",
      ),
    ],
  )
  .expect("the tree is written");
  let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
  let definitions: GameDefinitions =
    read_definitions("[entity.stairs]\n[level.cave]\n[level.hilltop]\n[level.shore]\n");
  let world: GameWorldFiles = create_test_pool(2)
    .install(|| GameWorldFiles::read(&tree, &definitions))
    .expect("the world reads");
  let contents: Vec<(&str, Vec<&str>, usize)> = world
    .graph
    .get_levels()
    .iter()
    .map(|level: &GraphLevel| {
      let contents: &LevelContents = &world.contents[&level.id];
      let patrols: Vec<&str> = contents.patrols.iter().map(|(name, _)| name).collect();

      (level.name.as_str(), patrols, contents.ladders.len())
    })
    .collect();

  assert_eq!(
    contents,
    [
      ("cave", vec![], 0),
      ("hilltop", vec!["high"], 0),
      ("shore", vec!["low"], 1)
    ]
  );
}
