use xray_level::{LevelAiGrid, LevelAiNodes};

use crate::navigation::navigation_cell::NavigationCell;
use crate::region::adjacency_list::AdjacencyList;
use crate::region::navigation_region::NavigationRegion;
use crate::region::region_components::RegionComponents;
use crate::region::region_graph::RegionGraph;

/// Groups an AI map's nodes into regions in the order of the nodes, so a map always gives the same ones.
pub(crate) struct RegionBuilder<'a> {
  grid: &'a LevelAiGrid,
  nodes: &'a LevelAiNodes,
  /// Region of each node, [`Self::NONE`] until it has one.
  node_regions: Vec<u32>,
  centres: Vec<NavigationCell>,
}

impl<'a> RegionBuilder<'a> {
  /// Region of a node in none yet; no map holds that many.
  const NONE: u32 = u32::MAX;

  pub(crate) fn new(grid: &'a LevelAiGrid, nodes: &'a LevelAiNodes) -> Self {
    Self {
      grid,
      nodes,
      node_regions: vec![Self::NONE; nodes.get_count()],
      centres: Vec::new(),
    }
  }

  /// Builds the regions, the links between them and their components.
  pub(crate) fn build(mut self) -> RegionGraph {
    for index in 0..self.node_regions.len() {
      if self.node_regions[index] == Self::NONE {
        self.fill(index as u32);
      }
    }

    let links: AdjacencyList = self.link();
    let components: RegionComponents = RegionComponents::find(self.centres.len(), &links);

    RegionGraph {
      node_regions: self.node_regions,
      regions: self
        .centres
        .into_iter()
        .zip(components.of_regions)
        .map(|(centre, component)| NavigationRegion { centre, component })
        .collect(),
      links,
      component_links: components.links,
    }
  }

  /// Fills a new region from node `seed` over the links that lead both ways inside its cluster.
  ///
  /// It takes one node per cell, so a floor that winds over itself goes on in another region. Within a region a cell
  /// therefore names one node.
  fn fill(&mut self, seed: u32) {
    let region: u32 = self.centres.len() as u32;
    let mut pending: Vec<u32> = vec![seed];
    let mut is_taken: [bool; NavigationCell::CLUSTER_CELLS] = [false; NavigationCell::CLUSTER_CELLS];
    let (mut columns, mut rows, mut count): (u64, u64, u64) = (0, 0, 0);

    self.node_regions[seed as usize] = region;

    while let Some(index) = pending.pop() {
      let (Some(links), Some(cell)) = (self.nodes.get_links(index as usize), self.get_cell(index)) else {
        continue;
      };

      is_taken[cell.get_cluster_index()] = true;
      columns += u64::from(cell.column);
      rows += u64::from(cell.row);
      count += 1;

      for to in links {
        // A link past the nodes means no neighbour.
        if self.node_regions.get(to as usize) != Some(&Self::NONE) {
          continue;
        }

        let (Some(back), Some(next)) = (self.nodes.get_links(to as usize), self.get_cell(to)) else {
          continue;
        };
        let slot: usize = next.get_cluster_index();

        if next.is_in_cluster_of(cell) && back.contains(&index) && !is_taken[slot] {
          is_taken[slot] = true;
          self.node_regions[to as usize] = region;
          pending.push(to);
        }
      }
    }

    self.centres.push(NavigationCell {
      column: (columns / count.max(1)) as u32,
      row: (rows / count.max(1)) as u32,
    });
  }

  /// Links each region to every other region its nodes link into.
  fn link(&self) -> AdjacencyList {
    let mut links: Vec<u64> = Vec::new();

    for (index, from) in self.node_regions.iter().enumerate() {
      for to in self.nodes.get_links(index).into_iter().flatten() {
        if let Some(to) = self.node_regions.get(to as usize)
          && to != from
        {
          links.push(AdjacencyList::pack(*from, *to));
        }
      }
    }

    AdjacencyList::new(self.centres.len(), links)
  }

  /// Returns the cell of node `index`, or `None` past the nodes.
  fn get_cell(&self, index: u32) -> Option<NavigationCell> {
    self
      .nodes
      .get_packed_xz(index as usize)
      .map(|packed| NavigationCell::unpack(self.grid, packed))
  }
}
