use xray_level::{LevelAiGrid, LevelAiNodes};
use xrf_collections::HashSet;

use crate::region::adjacency_list::AdjacencyList;
use crate::region::navigation_region::NavigationRegion;
use crate::region::region_builder::RegionBuilder;

/// Regions of a level and the links between them, over which long routes are searched (HPA*'s abstract graph, Unreal's
/// hierarchical navigation graph).
///
/// It is built from the AI map as a level loads and never saved, so nothing saved may name a region.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RegionGraph {
  /// Region of each node.
  pub(super) node_regions: Vec<u32>,
  pub(super) regions: Vec<NavigationRegion>,
  /// Links between regions.
  pub(super) links: AdjacencyList,
  /// Links between components.
  pub(super) component_links: AdjacencyList,
}

impl RegionGraph {
  /// Builds the regions of an AI map's `nodes` over its `grid`.
  pub(crate) fn new(grid: &LevelAiGrid, nodes: &LevelAiNodes) -> Self {
    RegionBuilder::new(grid, nodes).build()
  }

  /// Returns the number of regions.
  pub(crate) fn get_count(&self) -> usize {
    self.regions.len()
  }

  /// Returns the size of the graph in bytes.
  pub(crate) fn get_size(&self) -> usize {
    self.node_regions.len() * size_of::<u32>()
      + self.regions.len() * size_of::<NavigationRegion>()
      + self.links.get_size()
      + self.component_links.get_size()
  }

  /// Returns region `index`, or `None` past the regions.
  pub(crate) fn get(&self, index: u32) -> Option<&NavigationRegion> {
    self.regions.get(index as usize)
  }

  /// Returns the region of node `node`, or `None` past the nodes.
  pub(crate) fn find_region(&self, node: u32) -> Option<u32> {
    self.node_regions.get(node as usize).copied()
  }

  /// Returns the regions that region `index` links into.
  pub(crate) fn get_links(&self, index: u32) -> &[u32] {
    self.links.get(index)
  }

  /// Returns whether any walk leads from region `from` to region `to`, by their components and the links between those.
  pub(crate) fn is_reachable(&self, from: u32, to: u32) -> bool {
    let (Some(from), Some(to)) = (self.get(from), self.get(to)) else {
      return false;
    };

    // A component is numbered after every one it leads to.
    if from.component <= to.component {
      return from.component == to.component;
    }

    let mut seen: HashSet<u32> = HashSet::default();
    let mut pending: Vec<u32> = vec![from.component];

    while let Some(component) = pending.pop() {
      for next in self.component_links.get(component) {
        if *next == to.component {
          return true;
        }

        if *next > to.component && seen.insert(*next) {
          pending.push(*next);
        }
      }
    }

    false
  }
}
