use crate::tests::game_crate_tiers::headless::dependency_graph::DependencyGraph;
use crate::tests::game_crate_tiers::headless::windowed_path::WindowedPath;
use crate::tests::game_crate_tiers::tiers::crate_graph::CrateGraph;
use crate::tests::game_crate_tiers::tiers::tier::Tier;

impl CrateGraph {
  /// Every path from a crate of a headless tier to a windowed crate over `dependencies`, by crate in the graph's
  /// order; a crate of no known tier is left to its tier's check.
  pub(super) fn find_windowed<'a>(&'a self, dependencies: &'a DependencyGraph) -> Vec<WindowedPath<'a>> {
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

  /// The messages of the graph's paths to a windowed crate over `dependencies`.
  pub(super) fn list_windowed(&self, dependencies: &DependencyGraph) -> Vec<String> {
    self
      .find_windowed(dependencies)
      .iter()
      .map(ToString::to_string)
      .collect()
  }
}
