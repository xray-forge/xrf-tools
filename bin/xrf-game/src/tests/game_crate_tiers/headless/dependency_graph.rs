use xrf_collections::VecDeque;

use crate::tests::game_crate_tiers::headless::dependency_node::DependencyNode;
use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;

/// Crate names, or the start of one before a `-`.
const WINDOWED: &[&str] = &[
  "xrf-renderer",
  "xrf-audio",
  "xrf-world",
  "xrf-level-presentation",
  "sdl3",
  "egui",
  "wgpu",
  "naga",
  "cpal",
];

/// Third-party crates are known by name alone, so one that only another third-party crate pulls in is not seen.
pub(super) struct DependencyGraph {
  pub(super) packages: Vec<DependencyNode>,
}

impl DependencyGraph {
  pub(super) fn read(metadata: &CargoMetadata) -> Self {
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

  pub(super) fn is_windowed(name: &str) -> bool {
    WINDOWED.iter().any(|family| {
      name
        .strip_prefix(family)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    })
  }

  /// Finds the shortest path to each windowed crate, breadth first, without going on through one.
  pub(super) fn find_windowed<'a>(&'a self, start: &'a str) -> Vec<Vec<&'a str>> {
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
