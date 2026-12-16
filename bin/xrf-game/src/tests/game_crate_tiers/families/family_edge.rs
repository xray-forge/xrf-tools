use std::fmt::{self, Display, Formatter};

use crate::tests::game_crate_tiers::families::crate_family::CrateFamily;
use crate::tests::game_crate_tiers::metadata::cargo_dependency::CargoDependency;
use crate::tests::game_crate_tiers::tiers::crate_node::CrateNode;
use crate::tests::game_crate_tiers::tiers::edge_rule::EdgeRule;
use crate::tests::game_crate_tiers::tiers::tier::Tier;

/// A dependency on a crate of a family the crate's tier may not name.
pub(super) struct FamilyEdge<'a> {
  pub(super) from: &'a CrateNode,
  pub(super) tier: &'static Tier,
  pub(super) dependency: &'a CargoDependency,
  pub(super) family: &'static CrateFamily,
}

impl Display for FamilyEdge<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{} {}: {} ({}) -> {} ({})\n  {}",
      self.from.manifest,
      self.dependency.table(),
      self.from.name,
      self.tier.name,
      self.dependency.name,
      self.family.name,
      EdgeRule {
        rule: self.family.rule,
        fixes: self.family.fixes
      }
    )
  }
}
