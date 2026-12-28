use std::cmp::Reverse;

use xrf_collections::BinaryHeap;

use crate::search::search_link::SearchLink;
use crate::search::search_space::SearchSpace;

/// A* over a [`SearchSpace`]. It keeps only its buffers between searches.
///
/// Equal costs are ordered by slot, so a search repeats.
#[derive(Debug, Default)]
pub(crate) struct AStar<N> {
  /// Best way known to each node reached, by its slot.
  visits: Vec<Visit<N>>,
  open: BinaryHeap<Reverse<OpenNode>>,
  links: Vec<SearchLink<N>>,
  expanded: usize,
}

impl<N: Copy + Default> AStar<N> {
  /// Returns the nodes of the cheapest way through `space` to its goal, from the first on, or `None` when none leads
  /// there.
  pub(crate) fn find(&mut self, space: &mut impl SearchSpace<Node = N>) -> Option<Vec<N>> {
    self.visits.clear();
    self.open.clear();
    self.reach(space.enter(), None);

    while let Some(Reverse(open)) = self.open.pop() {
      let Visit { node, cost, .. } = self.visits[open.slot];

      // A cheaper way to the node was found since and has been followed.
      if open.total > cost.saturating_add(open.estimate) {
        continue;
      }

      self.expanded += 1;

      if space.is_goal(node) {
        return Some(self.trace(open.slot));
      }

      let mut links: Vec<SearchLink<N>> = std::mem::take(&mut self.links);

      space.collect_links(node, &mut links);

      for link in links.drain(..) {
        self.reach(
          SearchLink {
            cost: cost.saturating_add(link.cost),
            ..link
          },
          Some(open.slot),
        );
      }

      self.links = links;
    }

    None
  }

  /// Returns the number of nodes expanded by all searches so far.
  pub(crate) fn get_expanded(&self) -> usize {
    self.expanded
  }

  /// Records `link`, reached from the node in slot `from`, when no way as cheap is known. Its cost is that of the whole
  /// way.
  fn reach(&mut self, link: SearchLink<N>, from: Option<usize>) {
    if link.slot >= self.visits.len() {
      self.visits.resize(link.slot + 1, Visit::default());
    }

    let visit: &mut Visit<N> = &mut self.visits[link.slot];

    if link.cost < visit.cost {
      *visit = Visit {
        node: link.to,
        cost: link.cost,
        from: from.map_or(u32::MAX, |from| from as u32),
      };
      self.open.push(Reverse(OpenNode {
        total: link.cost.saturating_add(link.estimate),
        estimate: link.estimate,
        slot: link.slot,
      }));
    }
  }

  /// Returns the nodes of the way that led to `slot`, from the start.
  fn trace(&self, slot: usize) -> Vec<N> {
    let mut nodes: Vec<N> = Vec::new();
    let mut next: Option<&Visit<N>> = self.visits.get(slot);

    while let Some(visit) = next {
      nodes.push(visit.node);
      next = self.visits.get(visit.from as usize);
    }

    nodes.reverse();

    nodes
  }
}

/// Cheapest way known to a node.
#[derive(Clone, Copy, Debug)]
struct Visit<N> {
  node: N,
  cost: u32,
  /// Slot of the node before it; `u32::MAX` for the start.
  from: u32,
}

impl<N: Default> Default for Visit<N> {
  /// Creates the visit of a node not reached yet.
  fn default() -> Self {
    Self {
      node: N::default(),
      cost: u32::MAX,
      from: u32::MAX,
    }
  }
}

/// Node to expand, ordered by the cheapest whole way, then the nearest to the goal, then the lowest slot.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct OpenNode {
  /// Least cost of a way through the node to the goal.
  total: u32,
  estimate: u32,
  slot: usize,
}
