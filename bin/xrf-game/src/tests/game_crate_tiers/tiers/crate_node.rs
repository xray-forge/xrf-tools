use crate::tests::game_crate_tiers::tiers::crate_edge::CrateEdge;
use crate::tests::game_crate_tiers::tiers::tier::Tier;
use crate::tests::game_crate_tiers::tiers::tier_violation::TierViolation;

pub(crate) struct CrateNode {
  pub(crate) name: String,
  pub(crate) manifest: String,
  pub(crate) tier: Option<String>,
  pub(crate) edges: Vec<CrateEdge>,
}

impl CrateNode {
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

  pub(crate) fn fixture(name: &str, tier: Option<&str>) -> Self {
    Self {
      name: String::from(name),
      manifest: format!("crates/{name}/Cargo.toml"),
      tier: tier.map(String::from),
      edges: Vec::new(),
    }
  }

  pub(crate) fn naming(mut self, name: &str, table: &str) -> Self {
    self.edges.push(CrateEdge {
      name: String::from(name),
      table: String::from(table),
    });

    self
  }
}
