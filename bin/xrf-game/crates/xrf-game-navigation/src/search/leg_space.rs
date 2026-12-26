use crate::navigation::navigation_cell::NavigationCell;
use crate::navigation::navigation_filter::NavigationFilter;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::search::leg_goal::LegGoal;
use crate::search::search_link::SearchLink;
use crate::search::search_space::SearchSpace;

/// Nodes of a few regions on a route, searched for the next leg of a path. Steps lead to the four linked neighbours and
/// past the corners between them.
///
/// A node's slot follows from its region's place on the route and its cell there, so the search is as large as those
/// regions, not the level.
pub(crate) struct LegSpace<'a> {
  grid: &'a NavigationGrid,
  filter: NavigationFilter<'a>,
  /// Regions the leg stays in, from its start on.
  corridor: &'a [u32],
  goal: LegGoal,
  /// Cell the goal is measured to: the goal node's, or the middle of its region.
  target: NavigationCell,
}

impl<'a> LegSpace<'a> {
  /// Creates the space of `grid`'s nodes in the regions of `corridor` for a leg to `goal`, or `None` for a goal the
  /// level lacks.
  pub(crate) fn new(
    grid: &'a NavigationGrid,
    filter: NavigationFilter<'a>,
    corridor: &'a [u32],
    goal: LegGoal,
  ) -> Option<Self> {
    let target: NavigationCell = match goal {
      LegGoal::Node(node) => grid.get_cell(node)?,
      LegGoal::Region(region) => grid.get_regions().get(region)?.centre,
    };

    Some(Self {
      grid,
      filter,
      corridor,
      goal,
      target,
    })
  }

  /// Returns the step into node `to`, which costs `step` by itself, or `None` outside the corridor.
  fn step(&self, to: u32, step: u32) -> Option<SearchLink> {
    let region: u32 = self.grid.get_regions().find_region(to)?;
    let place: usize = self.corridor.iter().position(|held| *held == region)?;
    let cell: NavigationCell = self.grid.get_cell(to)?;

    Some(SearchLink {
      to,
      slot: place * NavigationCell::CLUSTER_CELLS + cell.get_cluster_index(),
      cost: step + self.filter.get_extra_cost(to),
      estimate: cell.get_cost_to(self.target),
    })
  }
}

impl SearchSpace for LegSpace<'_> {
  fn enter(&mut self, node: u32) -> Option<SearchLink> {
    Some(SearchLink {
      cost: 0,
      ..self.step(node, 0)?
    })
  }

  fn is_goal(&self, node: u32) -> bool {
    match self.goal {
      LegGoal::Node(goal) => node == goal,
      LegGoal::Region(goal) => self.grid.get_regions().find_region(node) == Some(goal),
    }
  }

  fn collect_links(&mut self, node: u32, links: &mut Vec<SearchLink>) {
    let beside: [Option<u32>; 4] = self.grid.get_links(node);

    for side in 0..beside.len() {
      let Some(to) = beside[side] else {
        continue;
      };
      let turned: usize = (side + 1) % beside.len();

      links.extend(self.step(to, NavigationCell::STRAIGHT_COST));

      // A corner is passed only when the links lead both ways round it to one node, as in a straight walk.
      if let Some(other) = beside[turned]
        && let Some(past) = self.grid.get_links(to)[turned]
        && self.grid.get_links(other)[side] == Some(past)
      {
        links.extend(self.step(past, NavigationCell::DIAGONAL_COST));
      }
    }
  }
}
