use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;
use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;
use crate::tests::game_crate_tiers::tiers::tier::Tier;
use crate::tests::game_crate_tiers::transport::transport_edge::TransportEdge;

/// The transport crates: the control endpoint's connection format, which only tools and the root name.
const TRANSPORT: &[&str] = &["xrf-game-wire"];

impl CrateGraph {
  /// Every dependency on a transport crate, by normal, dev and build edges alike, of a crate whose tier names none, in
  /// the graph's order and then the manifest's, read from `metadata`; a crate of no known tier is left to its tier's
  /// check.
  pub(super) fn find_transport<'a>(&'a self, metadata: &'a CargoMetadata) -> Vec<TransportEdge<'a>> {
    let mut edges: Vec<TransportEdge<'a>> = Vec::new();

    for from in &self.crates {
      let Some(tier) = from
        .tier
        .as_deref()
        .and_then(Tier::find)
        .filter(|tier| !tier.names_transport)
      else {
        continue;
      };
      let Some(package) = metadata.packages.iter().find(|package| package.name == from.name) else {
        continue;
      };

      edges.extend(
        package
          .dependencies
          .iter()
          .filter(|dependency| TRANSPORT.contains(&dependency.name.as_str()))
          .map(|dependency| TransportEdge { from, tier, dependency }),
      );
    }

    edges
  }

  /// The messages of the graph's dependencies on a transport crate from a tier that names none.
  pub(super) fn list_transport(&self, metadata: &CargoMetadata) -> Vec<String> {
    self.find_transport(metadata).iter().map(ToString::to_string).collect()
  }
}
