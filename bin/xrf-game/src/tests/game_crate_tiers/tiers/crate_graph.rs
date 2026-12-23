use std::path::Path;

use crate::tests::game_crate_tiers::fixtures::game_root;
use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;
use crate::tests::game_crate_tiers::metadata::cargo_package::CargoPackage;
use crate::tests::game_crate_tiers::tiers::crate_edge::CrateEdge;
use crate::tests::game_crate_tiers::tiers::crate_node::CrateNode;
use crate::tests::game_crate_tiers::tiers::tier::Tier;
use crate::tests::game_crate_tiers::tiers::tier_violation::TierViolation;

/// The game's crates and their edges to one another.
pub(crate) struct CrateGraph {
  pub(crate) crates: Vec<CrateNode>,
}

impl CrateGraph {
  /// The packages of `metadata` whose manifest's directory is `root` or below it, compared by path component, and
  /// their edges to one another, sorted by name.
  pub(crate) fn read(metadata: &CargoMetadata, root: &Path) -> Self {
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
  /// each edge to a tier its row does not name. An edge from or to a crate of no known tier is left to that crate's,
  /// and one naming itself, as benches reach their crate's fixtures, leaves no tier.
  fn find_violations(&self) -> Vec<TierViolation<'_>> {
    let mut violations: Vec<TierViolation<'_>> = Vec::new();

    for from in &self.crates {
      let Some(tier) = from.find_tier(&mut violations) else {
        continue;
      };

      for edge in from.edges.iter().filter(|edge| edge.name != from.name) {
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

  /// The real graph: the workspace's packages below this crate's directory.
  pub(crate) fn read_game() -> Self {
    Self::read(CargoMetadata::read_game(), game_root())
  }

  /// The messages of the graph's violations.
  pub(super) fn list_violations(&self) -> Vec<String> {
    self.find_violations().iter().map(ToString::to_string).collect()
  }

  /// A graph of two crates, `from` of tier `tier` naming `to` of tier `named` in `table`.
  pub(super) fn of_edge(tier: &str, named: &str, table: &str) -> Self {
    Self {
      crates: vec![
        CrateNode::fixture("xrf-game-from", Some(tier)).naming("xrf-game-to", table),
        CrateNode::fixture("xrf-game-to", Some(named)),
      ],
    }
  }
}
