//! The tiers of the game's crates, read from their manifests: each crate declares its tier in its own
//! `[package.metadata.xrf]`, and a crate names only the tiers its tier's row allows, by normal, dev and build edges
//! alike. The crates are the packages `cargo metadata` finds below this crate's directory, this one included; one with
//! no tier or an unknown one fails, so a new crate cannot go unchecked.
//!
//! The simulation's tiers build with no window: walked over normal dependencies alone, through every workspace
//! package, the closure of their crates reaches no crate of a windowed family. `cargo metadata --no-deps` lists only
//! the workspace's packages, so a third-party crate is seen only where a workspace package declares it: one pulled in
//! by another third-party crate alone is not seen.

use std::collections::VecDeque;
use std::fmt::{self, Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::Value;

/// A tier's row: the tiers its crates may name, the rule it keeps, the fixes for an edge it refuses, best first, and
/// whether its crates build with no window.
struct Tier {
  name: &'static str,
  names: &'static [&'static str],
  rule: &'static str,
  fixes: &'static [&'static str],
  headless: bool,
}

/// The tiers, each a row; a new tier is one more.
const TIERS: &[Tier] = &[
  Tier {
    name: "foundation",
    names: &["foundation"],
    rule: "A foundation crate names only foundation crates.",
    fixes: &[
      "moving what it needs into a foundation crate;",
      "declaring the crate in the tier of what it names, once it is no longer foundation.",
    ],
    headless: true,
  },
  Tier {
    name: "vocabulary",
    names: &["foundation"],
    rule: "A vocabulary crate names foundation crates, never another vocabulary crate.",
    fixes: &[
      "moving what both share into a foundation crate;",
      "merging the two crates, if they always change together.",
    ],
    headless: true,
  },
  Tier {
    name: "system",
    names: &["foundation", "vocabulary"],
    rule: "A system names foundation and vocabulary crates, never another system.",
    fixes: &[
      "rows or messages in `xrf-game-contract`;",
      "a small trait the calling crate owns and the state answers, as `HolderInventory`;",
      "merging the two crates, if they always change together.",
    ],
    headless: true,
  },
  Tier {
    name: "composition",
    names: &["foundation", "vocabulary", "system"],
    rule: "The composition names foundation, vocabulary and system crates, never presentation, tools or the root.",
    fixes: &[
      "moving what both read into a vocabulary or foundation crate;",
      "having presentation, tools or the root read the state, never the state them.",
    ],
    headless: true,
  },
  Tier {
    name: "presentation",
    names: &["foundation", "vocabulary", "system", "composition", "presentation"],
    rule: "A presentation crate names the simulation's crates and presentation crates, never tools or the root.",
    fixes: &[
      "moving what both use into a presentation crate;",
      "having the root hand it in through a type the presentation crate owns.",
    ],
    headless: false,
  },
  Tier {
    name: "tools",
    names: &[
      "foundation",
      "vocabulary",
      "system",
      "composition",
      "presentation",
      "tools",
    ],
    rule: "A tools crate names every tier but the root.",
    fixes: &[
      "moving what it needs from the root into a crate of a tier it names;",
      "having the root hand it in through a type the tools crate owns.",
    ],
    headless: false,
  },
  Tier {
    name: "root",
    names: &[
      "foundation",
      "vocabulary",
      "system",
      "composition",
      "presentation",
      "tools",
      "root",
    ],
    rule: "The root names every tier.",
    fixes: &[],
    headless: false,
  },
];

/// The manifest table declaring a crate's tier, under the key `tier`.
const TIER_TABLE: &str = "[package.metadata.xrf]";

/// The crate families that open a window, draw or play sound, each a crate's name or the start of one before a `-`.
const WINDOWED: &[&str] = &[
  "xrf-renderer",
  "xrf-audio",
  "xrf-world",
  "xrf-level-source",
  "xrf-session",
  "sdl3",
  "egui",
  "wgpu",
  "naga",
  "cpal",
];

impl Tier {
  fn find(name: &str) -> Option<&'static Self> {
    TIERS.iter().find(|tier| tier.name == name)
  }

  /// Every tier's name, in the table's order, as a message lists them.
  fn list_names() -> String {
    TIERS.iter().map(|tier| tier.name).collect::<Vec<&str>>().join(", ")
  }
}

/// What `cargo metadata --no-deps` answers, as far as the tiers read it.
#[derive(Deserialize)]
struct CargoMetadata {
  packages: Vec<CargoPackage>,
}

#[derive(Deserialize)]
struct CargoPackage {
  name: String,
  manifest_path: PathBuf,
  dependencies: Vec<CargoDependency>,
  /// The manifest's `[package.metadata]`, `null` without one.
  metadata: Value,
}

#[derive(Deserialize)]
struct CargoDependency {
  name: String,
  /// `dev` or `build`; `None` for a normal dependency.
  kind: Option<String>,
  /// The platform of a `[target.'<platform>'.*]` table.
  target: Option<String>,
}

impl CargoMetadata {
  /// Runs `cargo metadata` on the workspace of the manifest in `root`, reading its own packages alone.
  fn read(root: &Path) -> Self {
    let output: Output = Command::new(env!("CARGO"))
      .args([
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--locked",
        "--offline",
        "--manifest-path",
      ])
      .arg(root.join("Cargo.toml"))
      .output()
      .expect("cargo metadata starts");

    assert!(
      output.status.success(),
      "cargo metadata failed with {}:\n{}",
      output.status,
      String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice(&output.stdout).expect("cargo metadata answers in its format")
  }
}

impl CargoDependency {
  /// The manifest table declaring the dependency, as the manifest writes it.
  fn table(&self) -> String {
    let table: &str = match self.kind.as_deref() {
      Some("dev") => "dev-dependencies",
      Some("build") => "build-dependencies",
      _ => "dependencies",
    };

    match &self.target {
      Some(target) => format!("[target.'{target}'.{table}]"),
      None => format!("[{table}]"),
    }
  }
}

/// The game's crates and their edges to one another.
struct CrateGraph {
  crates: Vec<CrateNode>,
}

/// One crate: its manifest relative to the root's directory, the tier it declares as written, and its edges.
struct CrateNode {
  name: String,
  manifest: String,
  tier: Option<String>,
  edges: Vec<CrateEdge>,
}

/// A crate's dependency on another of the graph, and the manifest table declaring it.
struct CrateEdge {
  name: String,
  table: String,
}

/// A manifest breaking the tiers.
enum TierViolation<'a> {
  NoTier {
    manifest: &'a str,
  },
  UnknownTier {
    manifest: &'a str,
    tier: &'a str,
  },
  Edge {
    from: &'a CrateNode,
    edge: &'a CrateEdge,
    tier: &'static Tier,
    named: &'static Tier,
  },
}

impl CrateGraph {
  /// The packages of `metadata` whose manifest's directory is `root` or below it, compared by path component, and
  /// their edges to one another, sorted by name.
  fn read(metadata: &CargoMetadata, root: &Path) -> Self {
    let members: Vec<&CargoPackage> = metadata
      .packages
      .iter()
      .filter(|package| {
        package
          .manifest_path
          .parent()
          .is_some_and(|directory| directory.starts_with(root))
      })
      .collect();
    let names: Vec<&str> = members.iter().map(|package| package.name.as_str()).collect();
    let mut crates: Vec<CrateNode> = members
      .iter()
      .map(|package| CrateNode {
        name: package.name.clone(),
        manifest: package
          .manifest_path
          .strip_prefix(root)
          .expect("a member's manifest below the root")
          .to_string_lossy()
          .replace('\\', "/"),
        tier: package
          .metadata
          .pointer("/xrf/tier")
          .map(|tier| tier.as_str().map_or_else(|| tier.to_string(), String::from)),
        edges: package
          .dependencies
          .iter()
          .filter(|dependency| names.contains(&dependency.name.as_str()))
          .map(|dependency| CrateEdge {
            name: dependency.name.clone(),
            table: dependency.table(),
          })
          .collect(),
      })
      .collect();

    crates.sort_by(|left, right| left.name.cmp(&right.name));

    Self { crates }
  }

  /// Every manifest breaking the tiers, by crate in the graph's order: a crate with no tier or an unknown one, then
  /// each edge to a tier its row does not name. An edge from or to a crate of no known tier is left to that crate's.
  fn find_violations(&self) -> Vec<TierViolation<'_>> {
    let mut violations: Vec<TierViolation<'_>> = Vec::new();

    for from in &self.crates {
      let Some(tier) = from.find_tier(&mut violations) else {
        continue;
      };

      for edge in &from.edges {
        let named: Option<&'static Tier> = self
          .crates
          .iter()
          .find(|node| node.name == edge.name)
          .and_then(|node| node.tier.as_deref())
          .and_then(Tier::find);

        if let Some(named) = named.filter(|named| !tier.names.contains(&named.name)) {
          violations.push(TierViolation::Edge {
            from,
            edge,
            tier,
            named,
          });
        }
      }
    }

    violations
  }
}

impl CrateNode {
  /// The crate's tier, else `None` with its violation pushed to `violations`.
  fn find_tier<'a>(&'a self, violations: &mut Vec<TierViolation<'a>>) -> Option<&'static Tier> {
    let Some(name) = self.tier.as_deref() else {
      violations.push(TierViolation::NoTier {
        manifest: &self.manifest,
      });

      return None;
    };

    let tier: Option<&'static Tier> = Tier::find(name);

    if tier.is_none() {
      violations.push(TierViolation::UnknownTier {
        manifest: &self.manifest,
        tier: name,
      });
    }

    tier
  }
}

impl Display for TierViolation<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoTier { manifest } => write!(
        formatter,
        "{manifest}: declares no tier; add {TIER_TABLE} with tier = \"<tier>\", one of: {}",
        Tier::list_names()
      ),
      Self::UnknownTier { manifest, tier } => write!(
        formatter,
        "{manifest} {TIER_TABLE}: tier \"{tier}\" is none of: {}",
        Tier::list_names()
      ),
      Self::Edge {
        from,
        edge,
        tier,
        named,
      } => {
        write!(
          formatter,
          "{} {}: {} ({}) -> {} ({})\n  {}",
          from.manifest, edge.table, from.name, tier.name, edge.name, named.name, tier.rule
        )?;

        if !tier.fixes.is_empty() {
          write!(formatter, " Fix it by, in order:")?;
        }

        for (index, fix) in tier.fixes.iter().enumerate() {
          write!(formatter, "\n  {}. {fix}", index + 1)?;
        }

        Ok(())
      }
    }
  }
}

/// The workspace's packages and the names of their normal dependencies, a third-party crate only a name.
struct DependencyGraph {
  packages: Vec<DependencyNode>,
}

struct DependencyNode {
  name: String,
  dependencies: Vec<String>,
}

/// The shortest path of normal dependencies from a crate of a headless tier to a windowed crate, the start first.
struct WindowedPath<'a> {
  tier: &'static Tier,
  path: Vec<&'a str>,
}

impl DependencyGraph {
  /// Every package of `metadata` with its normal dependencies, a platform's own included.
  fn read(metadata: &CargoMetadata) -> Self {
    Self {
      packages: metadata
        .packages
        .iter()
        .map(|package| DependencyNode {
          name: package.name.clone(),
          dependencies: package
            .dependencies
            .iter()
            .filter(|dependency| dependency.kind.is_none())
            .map(|dependency| dependency.name.clone())
            .collect(),
        })
        .collect(),
    }
  }

  /// Whether `name` is a windowed family's crate: the family's name, or it followed by `-` and more.
  fn is_windowed(name: &str) -> bool {
    WINDOWED.iter().any(|family| {
      name
        .strip_prefix(family)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    })
  }

  /// The shortest path from `start` to each windowed crate its normal closure reaches, walked breadth first and never
  /// on through a windowed crate; a crate the graph does not hold is a leaf.
  fn find_windowed<'a>(&'a self, start: &'a str) -> Vec<Vec<&'a str>> {
    let mut seen: Vec<&str> = vec![start];
    let mut pending: VecDeque<Vec<&str>> = VecDeque::from([vec![start]]);
    let mut paths: Vec<Vec<&str>> = Vec::new();

    while let Some(path) = pending.pop_front() {
      let last: &str = path[path.len() - 1];
      let Some(node) = self.packages.iter().find(|node| node.name == last) else {
        continue;
      };

      for dependency in &node.dependencies {
        if seen.contains(&dependency.as_str()) {
          continue;
        }

        seen.push(dependency);

        let mut next: Vec<&str> = path.clone();

        next.push(dependency);

        if Self::is_windowed(dependency) {
          paths.push(next);
        } else {
          pending.push_back(next);
        }
      }
    }

    paths
  }
}

impl CrateGraph {
  /// Every path from a crate of a headless tier to a windowed crate over `dependencies`, by crate in the graph's
  /// order; a crate of no known tier is left to its tier's check.
  fn find_windowed<'a>(&'a self, dependencies: &'a DependencyGraph) -> Vec<WindowedPath<'a>> {
    let mut paths: Vec<WindowedPath<'a>> = Vec::new();

    for node in &self.crates {
      let Some(tier) = node.tier.as_deref().and_then(Tier::find).filter(|tier| tier.headless) else {
        continue;
      };

      paths.extend(
        dependencies
          .find_windowed(&node.name)
          .into_iter()
          .map(|path| WindowedPath { tier, path }),
      );
    }

    paths
  }
}

impl Display for WindowedPath<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{} ({}) -> {}\n  The simulation builds with no window: move the piece that needs it into presentation, or split \
       its data into a crate that names no window.",
      self.path[0],
      self.tier.name,
      self.path[1..].join(" -> ")
    )
  }
}

impl CrateNode {
  /// A crate of a synthetic graph, of `tier` unless `None`, with no edges yet.
  fn fixture(name: &str, tier: Option<&str>) -> Self {
    Self {
      name: String::from(name),
      manifest: format!("crates/{name}/Cargo.toml"),
      tier: tier.map(String::from),
      edges: Vec::new(),
    }
  }

  /// The crate with one more edge, to `name` declared in `table`.
  fn naming(mut self, name: &str, table: &str) -> Self {
    self.edges.push(CrateEdge {
      name: String::from(name),
      table: String::from(table),
    });

    self
  }
}

impl CrateGraph {
  /// The messages of the graph's violations.
  fn list_violations(&self) -> Vec<String> {
    self.find_violations().iter().map(ToString::to_string).collect()
  }

  /// A graph of two crates, `from` of tier `tier` naming `to` of tier `named` in `table`.
  fn of_edge(tier: &str, named: &str, table: &str) -> Self {
    Self {
      crates: vec![
        CrateNode::fixture("xrf-game-from", Some(tier)).naming("xrf-game-to", table),
        CrateNode::fixture("xrf-game-to", Some(named)),
      ],
    }
  }
}

/// The edges ruled allowed, written out apart from the table so that a changed row shows here.
const ALLOWED: &[&str] = &[
  "foundation -> foundation",
  "vocabulary -> foundation",
  "system -> foundation",
  "system -> vocabulary",
  "composition -> foundation",
  "composition -> vocabulary",
  "composition -> system",
  "presentation -> foundation",
  "presentation -> vocabulary",
  "presentation -> system",
  "presentation -> composition",
  "presentation -> presentation",
  "tools -> foundation",
  "tools -> vocabulary",
  "tools -> system",
  "tools -> composition",
  "tools -> presentation",
  "tools -> tools",
  "root -> foundation",
  "root -> vocabulary",
  "root -> system",
  "root -> composition",
  "root -> presentation",
  "root -> tools",
  "root -> root",
];

impl Tier {
  /// Every edge between two tiers as `ALLOWED` writes it, the allowed ones or the refused ones.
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
}

fn game_root() -> &'static Path {
  Path::new(env!("CARGO_MANIFEST_DIR"))
}

impl CargoMetadata {
  /// The workspace's metadata, read once for every test of the real graph.
  fn read_game() -> &'static Self {
    static METADATA: OnceLock<CargoMetadata> = OnceLock::new();

    METADATA.get_or_init(|| Self::read(game_root()))
  }
}

impl CrateGraph {
  /// The real graph: the workspace's packages below this crate's directory.
  fn read_game() -> Self {
    Self::read(CargoMetadata::read_game(), game_root())
  }

  /// The messages of the graph's paths to a windowed crate over `dependencies`.
  fn list_windowed(&self, dependencies: &DependencyGraph) -> Vec<String> {
    self
      .find_windowed(dependencies)
      .iter()
      .map(ToString::to_string)
      .collect()
  }
}

impl DependencyNode {
  /// A package of a synthetic graph with its normal dependencies.
  fn fixture(name: &str, dependencies: &[&str]) -> Self {
    Self {
      name: String::from(name),
      dependencies: dependencies.iter().copied().map(String::from).collect(),
    }
  }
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
fn names_in_each_row_only_tiers_of_the_table() {
  for (index, tier) in TIERS.iter().enumerate() {
    assert!(
      TIERS[..index].iter().all(|earlier| earlier.name != tier.name),
      "tier {} has two rows",
      tier.name
    );

    for named in tier.names {
      assert!(
        Tier::find(named).is_some(),
        "tier {} names tier {named}, which the table does not hold",
        tier.name
      );
    }
  }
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

#[test]
fn lets_each_tier_name_the_tiers_its_row_allows() {
  for edge in Tier::list_edges(true) {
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
  let refused: Vec<String> = Tier::list_edges(false);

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
  A system names foundation and vocabulary crates, never another system. Fix it by, in order:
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
       foundation, vocabulary, system, composition, presentation, tools, root",
      "crates/xrf-game-beta/Cargo.toml [package.metadata.xrf]: tier \"middle\" is none of: foundation, vocabulary, \
       system, composition, presentation, tools, root",
    ]
  );
}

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
      CrateNode::fixture("xrf-game-state", Some("composition")),
      CrateNode::fixture("xrf-game-view", Some("presentation")),
    ],
  };
  let dependencies: DependencyGraph = DependencyGraph {
    packages: vec![
      DependencyNode::fixture("xrf-game-alpha", &["xrf-shared"]),
      DependencyNode::fixture("xrf-game-state", &["xrf-game-alpha", "xrf-plain"]),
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
      "xrf-game-state (composition) -> xrf-game-alpha -> xrf-shared -> egui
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
    "xrf-sessions",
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
