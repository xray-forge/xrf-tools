use crate::tests::game_crate_tiers::families::crate_family::FAMILIES;
use crate::tests::game_crate_tiers::families::family_edge::FamilyEdge;
use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;
use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;
use crate::tests::game_crate_tiers::tiers::tier::Tier;

impl CrateGraph {
  fn find_family_edges<'a>(&'a self, metadata: &'a CargoMetadata) -> Vec<FamilyEdge<'a>> {
    let mut edges: Vec<FamilyEdge<'a>> = Vec::new();

    for from in &self.crates {
      let Some(tier) = from.tier.as_deref().and_then(Tier::find) else {
        continue;
      };
      let Some(package) = metadata.packages.iter().find(|package| package.name == from.name) else {
        continue;
      };

      for dependency in &package.dependencies {
        edges.extend(
          FAMILIES
            .iter()
            .filter(|family| family.crates.contains(&dependency.name.as_str()) && !family.tiers.contains(&tier.name))
            .map(|family| FamilyEdge {
              from,
              tier,
              dependency,
              family,
            }),
        );
      }
    }

    edges
  }

  pub(super) fn list_family_edges(&self, metadata: &CargoMetadata) -> Vec<String> {
    self
      .find_family_edges(metadata)
      .iter()
      .map(ToString::to_string)
      .collect()
  }
}
