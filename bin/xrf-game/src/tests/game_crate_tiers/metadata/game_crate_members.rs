use std::fs;
use std::path::{Path, PathBuf};

use crate::tests::game_crate_tiers::fixtures::game_root;
use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;
use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;

#[test]
fn reads_as_crates_the_root_and_every_crate_on_disk() {
  let mut read: Vec<String> = CrateGraph::read_game()
    .crates
    .iter()
    .map(|node| node.manifest.clone())
    .collect();
  let mut on_disk: Vec<String> = vec![String::from("Cargo.toml")];

  for entry in fs::read_dir(game_root().join("crates")).expect("the crates list") {
    let directory: PathBuf = entry.expect("a crate entry").path();

    if directory.join("Cargo.toml").is_file() {
      on_disk.push(format!(
        "crates/{}/Cargo.toml",
        directory.file_name().expect("a crate's name").to_string_lossy()
      ));
    }
  }

  read.sort();
  on_disk.sort();

  assert_eq!(read, on_disk);
}

#[test]
fn reads_as_crates_only_packages_below_the_root_by_path_component() {
  let metadata: CargoMetadata = serde_json::from_str(
    r#"{"packages": [
      {"name": "xrf-game", "manifest_path": "/workspace/bin/xrf-game/Cargo.toml", "metadata": {"xrf": {"tier": "root"}},
       "dependencies": [
         {"name": "serde", "kind": null, "target": null},
         {"name": "xrf-game-alpha", "kind": null, "target": null},
         {"name": "xrf-game-beta", "kind": "build", "target": "cfg(windows)"}]},
      {"name": "xrf-game-alpha", "manifest_path": "/workspace/bin/xrf-game/crates/xrf-game-alpha/Cargo.toml",
       "metadata": null,
       "dependencies": [
         {"name": "xrf-game-beta", "kind": "dev", "target": null},
         {"name": "xrf-game-mcp", "kind": null, "target": null}]},
      {"name": "xrf-game-beta", "manifest_path": "/workspace/bin/xrf-game/crates/xrf-game-beta/Cargo.toml",
       "metadata": {"xrf": {"tier": 3}}, "dependencies": []},
      {"name": "xrf-game-mcp", "manifest_path": "/workspace/bin/xrf-game-mcp/Cargo.toml",
       "metadata": {"xrf": {"tier": "tools"}}, "dependencies": []}
    ]}"#,
  )
  .expect("a metadata fixture");
  let graph: CrateGraph = CrateGraph::read(&metadata, Path::new("/workspace/bin/xrf-game"));
  let read: Vec<String> = graph
    .crates
    .iter()
    .map(|node| {
      let edges: Vec<String> = node
        .edges
        .iter()
        .map(|edge| format!("{} {}", edge.table, edge.name))
        .collect();

      format!("{} {} {:?}: {}", node.name, node.manifest, node.tier, edges.join(", "))
    })
    .collect();

  assert_eq!(
    read,
    vec![
      "xrf-game Cargo.toml Some(\"root\"): [dependencies] xrf-game-alpha, \
       [target.'cfg(windows)'.build-dependencies] xrf-game-beta",
      "xrf-game-alpha crates/xrf-game-alpha/Cargo.toml None: [dev-dependencies] xrf-game-beta",
      "xrf-game-beta crates/xrf-game-beta/Cargo.toml Some(\"3\"): ",
    ]
  );
}
