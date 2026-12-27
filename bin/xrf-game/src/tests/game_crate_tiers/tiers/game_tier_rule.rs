use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;
use crate::tests::game_crate_tiers::tiers::crate_node::CrateNode;
use crate::tests::game_crate_tiers::tiers::tier::TIERS;

/// Written apart from the table, so that a changed row fails here.
const ALLOWED: &[&str] = &[
  "foundation -> foundation",
  "vocabulary -> foundation",
  "system -> foundation",
  "system -> vocabulary",
  "behaviour -> foundation",
  "behaviour -> vocabulary",
  "behaviour -> system",
  "script -> foundation",
  "script -> vocabulary",
  "script -> system",
  "script -> behaviour",
  "composition -> foundation",
  "composition -> vocabulary",
  "composition -> system",
  "composition -> behaviour",
  "composition -> script",
  "server -> foundation",
  "server -> vocabulary",
  "server -> system",
  "server -> behaviour",
  "server -> script",
  "server -> composition",
  "server -> server",
  "presentation -> foundation",
  "presentation -> vocabulary",
  "presentation -> system",
  "presentation -> behaviour",
  "presentation -> script",
  "presentation -> composition",
  "presentation -> server",
  "presentation -> presentation",
  "tools -> foundation",
  "tools -> vocabulary",
  "tools -> system",
  "tools -> behaviour",
  "tools -> script",
  "tools -> composition",
  "tools -> server",
  "tools -> presentation",
  "tools -> tools",
  "root -> foundation",
  "root -> vocabulary",
  "root -> system",
  "root -> behaviour",
  "root -> script",
  "root -> composition",
  "root -> server",
  "root -> presentation",
  "root -> tools",
  "root -> root",
];

fn list_edges(allowed: bool) -> Vec<String> {
  TIERS
    .iter()
    .flat_map(|tier| {
      TIERS
        .iter()
        .map(move |named| format!("{} -> {}", tier.name, named.name))
    })
    .filter(|edge| ALLOWED.contains(&edge.as_str()) == allowed)
    .collect()
}

#[test]
fn keeps_every_game_crate_in_its_tier() {
  let violations: Vec<String> = CrateGraph::read_game().list_violations();

  assert!(
    violations.is_empty(),
    "The game's crates break their tiers:\n{}",
    violations.join("\n")
  );
}

#[test]
fn lets_each_tier_name_the_tiers_its_row_allows() {
  for edge in list_edges(true) {
    let (tier, named): (&str, &str) = edge.split_once(" -> ").expect("an edge");

    assert_eq!(
      CrateGraph::of_edge(tier, named, "[dependencies]").list_violations(),
      Vec::<String>::new(),
      "{edge}"
    );
  }
}

#[test]
fn refuses_each_edge_its_row_does_not_allow() {
  let refused: Vec<String> = list_edges(false);

  assert_eq!(refused.len(), TIERS.len() * TIERS.len() - ALLOWED.len());

  for edge in refused {
    let (tier, named): (&str, &str) = edge.split_once(" -> ").expect("an edge");
    let violations: Vec<String> = CrateGraph::of_edge(tier, named, "[dependencies]").list_violations();

    assert_eq!(violations.len(), 1, "{edge}: {violations:?}");
    assert!(
      violations[0].contains(&format!("xrf-game-from ({tier}) -> xrf-game-to ({named})")),
      "{edge}: {}",
      violations[0]
    );
  }
}

#[test]
fn counts_normal_dev_and_build_edges_alike() {
  for table in [
    "[dependencies]",
    "[dev-dependencies]",
    "[build-dependencies]",
    "[target.'cfg(windows)'.dependencies]",
  ] {
    let violations: Vec<String> = CrateGraph::of_edge("system", "system", table).list_violations();

    assert_eq!(violations.len(), 1, "{table}: {violations:?}");
    assert!(
      violations[0].starts_with(&format!("crates/xrf-game-from/Cargo.toml {table}: ")),
      "{}",
      violations[0]
    );
  }
}

#[test]
fn lets_a_crate_name_itself() {
  let node: CrateNode = CrateNode::fixture("xrf-game-alpha", Some("system"));
  let graph: CrateGraph = CrateGraph {
    crates: vec![node.naming("xrf-game-alpha", "[dev-dependencies]")],
  };

  assert_eq!(graph.list_violations(), Vec::<String>::new());
}

#[test]
fn names_the_manifest_table_edge_rule_and_fixes_of_a_refused_edge() {
  let graph: CrateGraph = CrateGraph {
    crates: vec![
      CrateNode::fixture("xrf-game-inventory", Some("system")),
      CrateNode::fixture("xrf-game-weapons", Some("system")).naming("xrf-game-inventory", "[dev-dependencies]"),
    ],
  };

  assert_eq!(
    graph.list_violations(),
    vec![
      "crates/xrf-game-weapons/Cargo.toml [dev-dependencies]: xrf-game-weapons (system) -> xrf-game-inventory (system)
  A system names foundation and vocabulary crates, never another system or a behaviour crate. Fix it by, in order:
  1. rows or messages in `xrf-game-contract`;
  2. a small trait the calling crate owns and the state answers, as `HolderInventory`;
  3. merging the two crates, if they always change together."
    ]
  );
}

#[test]
fn refuses_a_crate_with_no_tier_or_an_unknown_one_and_leaves_its_edges_to_it() {
  let graph: CrateGraph = CrateGraph {
    crates: vec![
      CrateNode::fixture("xrf-game-alpha", None).naming("xrf-game-gamma", "[dependencies]"),
      CrateNode::fixture("xrf-game-beta", Some("middle")).naming("xrf-game-gamma", "[dependencies]"),
      CrateNode::fixture("xrf-game-gamma", Some("system"))
        .naming("xrf-game-alpha", "[dependencies]")
        .naming("xrf-game-beta", "[dependencies]"),
    ],
  };

  assert_eq!(
    graph.list_violations(),
    vec![
      "crates/xrf-game-alpha/Cargo.toml: declares no tier; add [package.metadata.xrf] with tier = \"<tier>\", one of: \
       foundation, vocabulary, system, behaviour, script, composition, server, presentation, tools, root",
      "crates/xrf-game-beta/Cargo.toml [package.metadata.xrf]: tier \"middle\" is none of: foundation, vocabulary, \
       system, behaviour, script, composition, server, presentation, tools, root",
    ]
  );
}
