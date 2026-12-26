use xrf_collections::HashMap;

use crate::navigation::navigation_cell::NavigationCell;
use crate::region::region_graph::RegionGraph;
use crate::search::search_link::SearchLink;
use crate::search::search_space::SearchSpace;

/// Regions of a level, searched for a route by steps from the middle of one to the middle of the next.
///
/// It grows with the regions a search reaches, not with the level.
pub(crate) struct RouteSpace<'a> {
  regions: &'a RegionGraph,
  goal: u32,
  /// Middle of the goal's region.
  target: NavigationCell,
  slots: HashMap<u32, usize>,
}

impl<'a> RouteSpace<'a> {
  /// Creates the space of `regions` for a route to region `goal`, or `None` past the regions.
  pub(crate) fn new(regions: &'a RegionGraph, goal: u32) -> Option<Self> {
    Some(Self {
      regions,
      goal,
      target: regions.get(goal)?.centre,
      slots: HashMap::default(),
    })
  }

  /// Returns the step into region `to`, which costs `cost`.
  fn step(&mut self, to: u32, cost: u32, centre: NavigationCell) -> SearchLink {
    let next: usize = self.slots.len();

    SearchLink {
      to,
      slot: *self.slots.entry(to).or_insert(next),
      cost,
      estimate: centre.get_cost_to(self.target),
    }
  }
}

impl SearchSpace for RouteSpace<'_> {
  fn enter(&mut self, node: u32) -> Option<SearchLink> {
    let centre: NavigationCell = self.regions.get(node)?.centre;

    Some(self.step(node, 0, centre))
  }

  fn is_goal(&self, node: u32) -> bool {
    node == self.goal
  }

  fn collect_links(&mut self, node: u32, links: &mut Vec<SearchLink>) {
    let regions: &RegionGraph = self.regions;
    let Some(from) = regions.get(node) else {
      return;
    };

    for to in regions.get_links(node) {
      if let Some(region) = regions.get(*to) {
        links.push(self.step(*to, from.centre.get_cost_to(region.centre), region.centre));
      }
    }
  }
}
