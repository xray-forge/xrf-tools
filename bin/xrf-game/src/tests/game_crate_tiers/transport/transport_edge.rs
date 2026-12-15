use std::fmt::{self, Display, Formatter};

use crate::tests::game_crate_tiers::metadata::cargo_dependency::CargoDependency;
use crate::tests::game_crate_tiers::tiers::crate_node::CrateNode;
use crate::tests::game_crate_tiers::tiers::tier::Tier;

/// A dependency of a crate of a tier below the tools on a transport crate.
pub(super) struct TransportEdge<'a> {
  pub(super) from: &'a CrateNode,
  pub(super) tier: &'static Tier,
  pub(super) dependency: &'a CargoDependency,
}

impl Display for TransportEdge<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{} {}: {} ({}) -> {} (transport)
  The game below its tools knows no transport: only tools and the root name the connection's format. Fix it by, in \
       order:
  1. keeping the game's own fact and mapping it to the wire's value in a tools crate or the root, as the replay \
       verdict's exit code;
  2. moving the piece that needs the connection into a tools crate.",
      self.from.manifest,
      self.dependency.table(),
      self.from.name,
      self.tier.name,
      self.dependency.name
    )
  }
}
