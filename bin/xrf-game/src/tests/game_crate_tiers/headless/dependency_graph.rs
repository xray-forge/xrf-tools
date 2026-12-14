use std::collections::VecDeque;

use crate::tests::game_crate_tiers::headless::dependency_node::DependencyNode;
use crate::tests::game_crate_tiers::metadata::cargo_metadata::CargoMetadata;

/// The crate families that open a window, draw or play sound, each a crate's name or the start of one before a `-`.
const WINDOWED: &[&str] = &[
  "xrf-renderer",
  "xrf-audio",
  "xrf-world",
  "xrf-level-source",
  "xrf-session",
  "sdl3",
  "egui",
  "wgpu",
  "naga",
  "cpal",
];

/// The workspace's packages and the names of their normal dependencies, a third-party crate only a name.
pub(super) struct DependencyGraph {
  pub(super) packages: Vec<DependencyNode>,
}

impl DependencyGraph {
  /// Every package of `metadata` with its normal dependencies, a platform's own included.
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

  /// Whether `name` is a windowed family's crate: the family's name, or it followed by `-` and more.
  pub(super) fn is_windowed(name: &str) -> bool {
    WINDOWED.iter().any(|family| {
      name
        .strip_prefix(family)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    })
  }

  /// The shortest path from `start` to each windowed crate its normal closure reaches, walked breadth first and never
  /// on through a windowed crate; a crate the graph does not hold is a leaf.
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
