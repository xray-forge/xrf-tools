use std::path::Path;

use crate::tests::game_crate_tiers::families::crate_family::{CrateFamily, FAMILIES};
use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;
use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;
use crate::tests::game_crate_tiers::tiers::tier::TIERS;

/// Each family's crate ruled allowed from a tier, written out apart from the table so that a changed row shows here.
const ALLOWED: &[&str] = &[
  "tools -> xrf-game-wire (transport)",
  "root -> xrf-game-wire (transport)",
  "server -> xrf-vfs (tree)",
  "server -> xrf-ltx-project (tree)",
  "server -> xrf-level-source (tree)",
  "server -> xrf-session (tree)",
  "presentation -> xrf-vfs (tree)",
  "presentation -> xrf-ltx-project (tree)",
  "presentation -> xrf-level-source (tree)",
  "presentation -> xrf-session (tree)",
  "tools -> xrf-vfs (tree)",
  "tools -> xrf-ltx-project (tree)",
  "tools -> xrf-level-source (tree)",
  "tools -> xrf-session (tree)",
  "root -> xrf-vfs (tree)",
  "root -> xrf-ltx-project (tree)",
  "root -> xrf-level-source (tree)",
  "root -> xrf-session (tree)",
];

/// Every crate of every family, with its family.
fn list_family_crates() -> impl Iterator<Item = (&'static CrateFamily, &'static str)> {
  FAMILIES
    .iter()
    .flat_map(|family| family.crates.iter().map(move |name| (family, *name)))
}

/// The messages of one crate of `tier` naming `named` as `kind` (`null`, `"dev"` or `"build"`) for `target`.
fn list_edges(tier: &str, named: &str, (kind, target): (&str, &str)) -> Vec<String> {
  let metadata: CargoMetadata = serde_json::from_str(&format!(
    r#"{{"packages": [
      {{"name": "xrf-game-from", "manifest_path": "/workspace/bin/xrf-game/crates/xrf-game-from/Cargo.toml",
       "metadata": {{"xrf": {{"tier": "{tier}"}}}},
       "dependencies": [{{"name": "{named}", "kind": {kind}, "target": {target}}}]}},
      {{"name": "{named}", "manifest_path": "/workspace/crates/{named}/Cargo.toml", "metadata": null,
       "dependencies": []}}
    ]}}"#
  ))
  .expect("a metadata fixture");

  CrateGraph::read(&metadata, Path::new("/workspace/bin/xrf-game")).list_family_edges(&metadata)
}

#[test]
fn keeps_every_game_crate_clear_of_the_families_its_tier_may_not_name() {
  let edges: Vec<String> = CrateGraph::read_game().list_family_edges(CargoMetadata::read_game());

  assert!(
    edges.is_empty(),
    "The game's crates name a crate their tier may not:\n{}",
    edges.join("\n")
  );
}

#[test]
fn holds_only_packages_of_the_workspace_in_each_family() {
  for (family, name) in list_family_crates() {
    assert!(
      CargoMetadata::read_game()
        .packages
        .iter()
        .any(|package| package.name == name),
      "the {} family holds {name}, which the workspace does not",
      family.name
    );
  }
}

#[test]
fn lets_only_the_ruled_tiers_name_each_family() {
  let mut allowed: usize = 0;

  for (family, name) in list_family_crates() {
    for tier in TIERS {
      let edge: String = format!("{} -> {name} ({})", tier.name, family.name);
      let edges: Vec<String> = list_edges(tier.name, name, ("null", "null"));

      if ALLOWED.contains(&edge.as_str()) {
        allowed += 1;
        assert_eq!(edges, Vec::<String>::new(), "{edge}");
      } else {
        assert_eq!(edges.len(), 1, "{edge}: {edges:?}");
        assert!(
          edges[0].contains(&format!("xrf-game-from ({}) -> {name} ({})", tier.name, family.name)),
          "{edge}: {}",
          edges[0]
        );
      }
    }
  }

  assert_eq!(allowed, ALLOWED.len());
}

#[test]
fn refuses_normal_dev_and_build_edges_to_a_family_alike() {
  for (_, name) in list_family_crates() {
    for (kind, target, table) in [
      ("null", "null", "[dependencies]"),
      (r#""dev""#, "null", "[dev-dependencies]"),
      (r#""build""#, "null", "[build-dependencies]"),
      ("null", r#""cfg(windows)""#, "[target.'cfg(windows)'.dependencies]"),
    ] {
      let edges: Vec<String> = list_edges("composition", name, (kind, target));

      assert_eq!(edges.len(), 1, "{name} {table}: {edges:?}");
      assert!(
        edges[0].starts_with(&format!("crates/xrf-game-from/Cargo.toml {table}: ")),
        "{}",
        edges[0]
      );
    }
  }
}

#[test]
fn names_the_manifest_table_edge_rule_and_fixes_of_a_transport_edge() {
  assert_eq!(
    list_edges("composition", "xrf-game-wire", (r#""dev""#, "null")),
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

#[test]
fn names_the_manifest_table_edge_rule_and_fixes_of_a_tree_edge() {
  assert_eq!(
    list_edges("composition", "xrf-vfs", ("null", "null")),
    vec![
      "crates/xrf-game-from/Cargo.toml [dependencies]: xrf-game-from (composition) -> xrf-vfs (tree)
  The game below its server opens no tree: only the server and the tiers above it name a crate that opens one, its \
       configs or a level of it. Fix it by, in order:
  1. reading it in the server and handing in what was read, as `GameStartParts`;
  2. asking a source handed in for what is read later, as `ConfigSource`;
  3. moving the piece that opens the tree into the server."
    ]
  );
}
