use std::path::Path;

use crate::tests::game_crate_tiers::headless::dependency_graph::DependencyGraph;
use crate::tests::game_crate_tiers::headless::dependency_node::DependencyNode;
use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;
use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;
use crate::tests::game_crate_tiers::tiers::crate_node::CrateNode;

#[test]
fn keeps_the_simulation_tiers_clear_of_every_windowed_crate() {
  let paths: Vec<String> = CrateGraph::read_game().list_windowed(&DependencyGraph::read(CargoMetadata::read_game()));

  assert!(
    paths.is_empty(),
    "The simulation's crates reach a windowed crate:\n{}",
    paths.join("\n")
  );
}

#[test]
fn names_the_whole_path_from_each_headless_crate_to_a_windowed_one() {
  let graph: CrateGraph = CrateGraph {
    crates: vec![
      CrateNode::fixture("xrf-game-alpha", Some("system")),
      CrateNode::fixture("xrf-game-beta", Some("behaviour")),
      CrateNode::fixture("xrf-game-state", Some("composition")),
      CrateNode::fixture("xrf-game-server", Some("server")),
      CrateNode::fixture("xrf-game-view", Some("presentation")),
    ],
  };
  let dependencies: DependencyGraph = DependencyGraph {
    packages: vec![
      DependencyNode::fixture("xrf-game-alpha", &["xrf-shared"]),
      DependencyNode::fixture("xrf-game-beta", &["xrf-game-alpha"]),
      DependencyNode::fixture("xrf-game-state", &["xrf-game-alpha", "xrf-plain"]),
      DependencyNode::fixture("xrf-game-server", &["xrf-plain", "egui"]),
      DependencyNode::fixture("xrf-game-view", &["egui"]),
      DependencyNode::fixture("xrf-plain", &["log"]),
      DependencyNode::fixture("xrf-shared", &["log", "egui"]),
    ],
  };

  assert_eq!(
    graph.list_windowed(&dependencies),
    vec![
      "xrf-game-alpha (system) -> xrf-shared -> egui
  The simulation builds with no window: move the piece that needs it into presentation, or split its data into a \
       crate that names no window.",
      "xrf-game-beta (behaviour) -> xrf-game-alpha -> xrf-shared -> egui
  The simulation builds with no window: move the piece that needs it into presentation, or split its data into a \
       crate that names no window.",
      "xrf-game-state (composition) -> xrf-game-alpha -> xrf-shared -> egui
  The simulation builds with no window: move the piece that needs it into presentation, or split its data into a \
       crate that names no window.",
      "xrf-game-server (server) -> egui
  The simulation builds with no window: move the piece that needs it into presentation, or split its data into a \
       crate that names no window.",
    ]
  );
}

#[test]
fn matches_a_windowed_family_by_its_name_or_its_name_and_a_dash() {
  for name in [
    "egui",
    "xrf-renderer",
    "xrf-renderer-core",
    "xrf-audio-scene",
    "xrf-level-presentation",
    "sdl3-sys",
    "wgpu-types",
  ] {
    assert!(DependencyGraph::is_windowed(name), "{name} is windowed");
  }

  for name in [
    "xrf-worldgen",
    "xrf-game-world",
    "egui_extras",
    "xrf-renderers",
    "nagare",
    "xrf-session",
    "xrf-level-source",
  ] {
    assert!(!DependencyGraph::is_windowed(name), "{name} is not windowed");
  }
}

#[test]
fn walks_only_normal_edges_toward_a_window() {
  let metadata: CargoMetadata = serde_json::from_str(
    r#"{"packages": [
      {"name": "xrf-game-alpha", "manifest_path": "/workspace/bin/xrf-game/crates/xrf-game-alpha/Cargo.toml",
       "metadata": {"xrf": {"tier": "system"}},
       "dependencies": [
         {"name": "egui", "kind": "dev", "target": null},
         {"name": "xrf-renderer", "kind": "build", "target": null},
         {"name": "xrf-tool", "kind": "dev", "target": null}]},
      {"name": "xrf-game-beta", "manifest_path": "/workspace/bin/xrf-game/crates/xrf-game-beta/Cargo.toml",
       "metadata": {"xrf": {"tier": "system"}},
       "dependencies": [{"name": "sdl3", "kind": null, "target": "cfg(windows)"}]},
      {"name": "xrf-tool", "manifest_path": "/workspace/crates/xrf-tool/Cargo.toml", "metadata": null,
       "dependencies": [{"name": "wgpu", "kind": null, "target": null}]}
    ]}"#,
  )
  .expect("a metadata fixture");
  let graph: CrateGraph = CrateGraph::read(&metadata, Path::new("/workspace/bin/xrf-game"));
  let paths: Vec<String> = graph
    .find_windowed(&DependencyGraph::read(&metadata))
    .iter()
    .map(|path| path.path.join(" -> "))
    .collect();

  assert_eq!(paths, vec!["xrf-game-beta -> sdl3"]);
}
