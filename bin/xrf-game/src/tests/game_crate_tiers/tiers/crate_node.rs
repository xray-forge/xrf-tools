use crate::tests::game_crate_tiers::tiers::crate_edge::CrateEdge;
use crate::tests::game_crate_tiers::tiers::tier::Tier;
use crate::tests::game_crate_tiers::tiers::tier_violation::TierViolation;

/// One crate: its manifest relative to the root's directory, the tier it declares as written, and its edges.
pub(crate) struct CrateNode {
  pub(crate) name: String,
  pub(crate) manifest: String,
  pub(crate) tier: Option<String>,
  pub(crate) edges: Vec<CrateEdge>,
}

impl CrateNode {
  /// The crate's tier, else `None` with its violation pushed to `violations`.
  pub(super) fn find_tier<'a>(&'a self, violations: &mut Vec<TierViolation<'a>>) -> Option<&'static Tier> {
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

  /// A crate of a synthetic graph, of `tier` unless `None`, with no edges yet.
  pub(crate) fn fixture(name: &str, tier: Option<&str>) -> Self {
    Self {
      name: String::from(name),
      manifest: format!("crates/{name}/Cargo.toml"),
      tier: tier.map(String::from),
      edges: Vec::new(),
    }
  }

  /// The crate with one more edge, to `name` declared in `table`.
  pub(crate) fn naming(mut self, name: &str, table: &str) -> Self {
    self.edges.push(CrateEdge {
      name: String::from(name),
      table: String::from(table),
    });

    self
  }
}
