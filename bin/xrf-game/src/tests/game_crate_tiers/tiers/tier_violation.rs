use std::fmt::{self, Display, Formatter};

use crate::tests::game_crate_tiers::tiers::crate_edge::CrateEdge;
use crate::tests::game_crate_tiers::tiers::crate_node::CrateNode;
use crate::tests::game_crate_tiers::tiers::tier::{TIER_TABLE, Tier};

/// A manifest breaking the tiers.
pub(super) enum TierViolation<'a> {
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
