use xrf_collections::HashMap;
use xrf_math::glam::Vec2;

use crate::cluster::navigation_clusters::NavigationClusters;
use crate::path::leg_space::LegSpace;
use crate::search::search_link::SearchLink;
use crate::search::search_space::SearchSpace;

/// Clusters of a mesh, searched for a route by steps from the middle of one to the middle of the next.
///
/// It grows with the clusters a search reaches, not with the level.
pub(crate) struct RouteSpace<'a> {
  clusters: &'a NavigationClusters,
  start: u32,
  goal: u32,
  slots: HashMap<u32, usize>,
}

impl<'a> RouteSpace<'a> {
  /// Creates the space of `clusters` for a route from cluster `start` to `goal`.
  pub(crate) fn new(clusters: &'a NavigationClusters, start: u32, goal: u32) -> Self {
    Self {
      clusters,
      start,
      goal,
      slots: HashMap::default(),
    }
  }

  /// Returns the step from `from` into cluster `to`.
  fn step(&mut self, from: Vec2, to: u32) -> SearchLink<u32> {
    let next: usize = self.slots.len();
    let centre: Vec2 = self.clusters.get(to).centre;

    SearchLink {
      to,
      slot: *self.slots.entry(to).or_insert(next),
      cost: LegSpace::compute_cost(from.distance(centre)),
      estimate: LegSpace::compute_cost(centre.distance(self.clusters.get(self.goal).centre)),
    }
  }
}

impl SearchSpace for RouteSpace<'_> {
  type Node = u32;

  fn enter(&mut self) -> SearchLink<u32> {
    self.step(self.clusters.get(self.start).centre, self.start)
  }

  fn is_goal(&self, node: u32) -> bool {
    node == self.goal
  }

  fn collect_links(&mut self, node: u32, links: &mut Vec<SearchLink<u32>>) {
    let clusters: &NavigationClusters = self.clusters;
    let centre: Vec2 = clusters.get(node).centre;

    links.extend(clusters.get_ways(node).iter().map(|to| self.step(centre, *to)));
  }
}
