use std::path::Path;

use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;
use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;
use crate::tests::game_crate_tiers::tiers::tier::TIERS;

/// The tiers ruled to name a transport crate, written out apart from the table so that a changed row shows here.
const NAMING: &[&str] = &["tools", "root"];

/// The metadata of one crate of `tier` naming the wire as `kind` (`null`, `"dev"` or `"build"`) for `target`.
fn of_wire_edge(tier: &str, kind: &str, target: &str) -> CargoMetadata {
  serde_json::from_str(&format!(
    r#"{{"packages": [
      {{"name": "xrf-game-from", "manifest_path": "/workspace/bin/xrf-game/crates/xrf-game-from/Cargo.toml",
       "metadata": {{"xrf": {{"tier": "{tier}"}}}},
       "dependencies": [{{"name": "xrf-game-wire", "kind": {kind}, "target": {target}}}]}},
      {{"name": "xrf-game-wire", "manifest_path": "/workspace/crates/xrf-game-wire/Cargo.toml", "metadata": null,
       "dependencies": []}}
    ]}}"#
  ))
  .expect("a metadata fixture")
}

/// The messages of `metadata`'s dependencies on a transport crate from a tier that names none.
fn list_transport(metadata: &CargoMetadata) -> Vec<String> {
  CrateGraph::read(metadata, Path::new("/workspace/bin/xrf-game")).list_transport(metadata)
}

#[test]
fn keeps_every_crate_below_the_tools_clear_of_the_transport() {
  let edges: Vec<String> = CrateGraph::read_game().list_transport(CargoMetadata::read_game());

  assert!(
    edges.is_empty(),
    "The game's crates below its tools name a transport crate:\n{}",
    edges.join("\n")
  );
}

#[test]
fn lets_only_the_tools_and_the_root_name_the_wire() {
  for tier in TIERS {
    let edges: Vec<String> = list_transport(&of_wire_edge(tier.name, "null", "null"));

    if NAMING.contains(&tier.name) {
      assert_eq!(edges, Vec::<String>::new(), "{}", tier.name);
    } else {
      assert_eq!(edges.len(), 1, "{}: {edges:?}", tier.name);
      assert!(
        edges[0].contains(&format!("xrf-game-from ({}) -> xrf-game-wire (transport)", tier.name)),
        "{}: {}",
        tier.name,
        edges[0]
      );
    }
  }
}

#[test]
fn refuses_normal_dev_and_build_edges_to_the_wire_alike() {
  for (kind, target, table) in [
    ("null", "null", "[dependencies]"),
    (r#""dev""#, "null", "[dev-dependencies]"),
    (r#""build""#, "null", "[build-dependencies]"),
    ("null", r#""cfg(windows)""#, "[target.'cfg(windows)'.dependencies]"),
  ] {
    let edges: Vec<String> = list_transport(&of_wire_edge("composition", kind, target));

    assert_eq!(edges.len(), 1, "{table}: {edges:?}");
    assert!(
      edges[0].starts_with(&format!("crates/xrf-game-from/Cargo.toml {table}: ")),
      "{}",
      edges[0]
    );
  }
}

#[test]
fn names_the_manifest_table_edge_rule_and_fixes_of_a_transport_edge() {
  assert_eq!(
    list_transport(&of_wire_edge("composition", r#""dev""#, "null")),
    vec![
      "crates/xrf-game-from/Cargo.toml [dev-dependencies]: xrf-game-from (composition) -> xrf-game-wire (transport)
  The game below its tools knows no transport: only tools and the root name the connection's format. Fix it by, in \
       order:
  1. keeping the game's own fact and mapping it to the wire's value in a tools crate or the root, as the replay \
       verdict's exit code;
  2. moving the piece that needs the connection into a tools crate."
    ]
  );
}
