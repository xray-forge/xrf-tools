use crate::navigation::navigation_filter::NavigationFilter;
use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;
use crate::path::path_leg::PathLeg;
use crate::path::path_turn::PathTurn;
use crate::region::region_graph::RegionGraph;
use crate::search::a_star::AStar;
use crate::search::leg_goal::LegGoal;
use crate::search::leg_space::LegSpace;
use crate::search::route_space::RouteSpace;

/// Finds paths over a level a leg at a time (HPA*): a route over its regions, searched anew for each leg, then the leg
/// over the nodes of the next few regions of it, straightened. A search always ends, so none is ever half done.
#[derive(Debug)]
pub(crate) struct PathSearch<'a> {
  grid: &'a NavigationGrid,
  routes: AStar,
  legs: AStar,
}

impl<'a> PathSearch<'a> {
  /// Regions a leg leads ahead on a route longer than that: some 60 m of a shipped map.
  const LEG_REGIONS: usize = 3;

  pub(crate) fn new(grid: &'a NavigationGrid) -> Self {
    Self {
      grid,
      routes: AStar::default(),
      legs: AStar::default(),
    }
  }

  /// Nodes and regions its searches looked past so far.
  pub(crate) fn get_expanded(&self) -> usize {
    self.routes.get_expanded() + self.legs.get_expanded()
  }

  /// Finds the next leg of the way from `from` to `goal` for a creature walking by `filter`; `None` where no way leads
  /// there, which is known before searching.
  pub(crate) fn find_leg(
    &mut self,
    from: NavigationLocation,
    goal: NavigationLocation,
    filter: NavigationFilter<'_>,
  ) -> Option<PathLeg> {
    let regions: &RegionGraph = self.grid.get_regions();
    let start: u32 = regions.find_region(from.level_vertex)?;
    let end: u32 = regions.find_region(goal.level_vertex)?;

    if !regions.is_reachable(start, end) {
      return None;
    }

    let mut route: Vec<u32> = self.routes.find(&mut RouteSpace::new(regions, end)?, start)?;
    let is_last: bool = route.len() <= Self::LEG_REGIONS + 1;

    route.truncate(Self::LEG_REGIONS + 1);

    let target: LegGoal = if is_last {
      LegGoal::Node(goal.level_vertex)
    } else {
      LegGoal::Region(*route.last()?)
    };
    let nodes: Vec<u32> = self.legs.find(
      &mut LegSpace::new(self.grid, filter, &route, target)?,
      from.level_vertex,
    )?;

    Some(PathLeg {
      turns: self.straighten(from, &nodes, is_last.then_some(goal), filter),
      is_last,
    })
  }

  /// Keeps the turns of the way over `nodes` from `from`, each the furthest walked to in a straight line from the one
  /// before at no more cost than the nodes it leaves out, found by doubling the reach and then halving it. A way ending
  /// at `goal` leads there from its last turn kept, and the goal is no turn.
  fn straighten(
    &self,
    from: NavigationLocation,
    nodes: &[u32],
    goal: Option<NavigationLocation>,
    filter: NavigationFilter<'_>,
  ) -> Vec<PathTurn> {
    let last: usize = nodes.len().saturating_sub(1);
    let locate = |place: usize| -> Option<NavigationLocation> {
      match goal {
        Some(goal) if place == last => Some(goal),
        _ => self.grid.get_node_location(nodes[place]),
      }
    };
    // What each node and all before it cost beside the steps.
    let costs: Vec<u32> = nodes
      .iter()
      .scan(0, |cost, node| {
        *cost += filter.get_extra_cost(*node);

        Some(*cost)
      })
      .collect();
    let mut turns: Vec<PathTurn> = Vec::new();
    let (mut at, mut place): (NavigationLocation, usize) = (from, 0);

    while place < last {
      let is_clear = |ahead: usize| -> bool {
        locate(place + ahead)
          .and_then(|to| filter.measure_walk(at, to))
          .is_some_and(|cost| cost <= costs[place + ahead] - costs[place])
      };
      let (mut clear, mut reach): (usize, usize) = (1, 2);

      while place + reach <= last && is_clear(reach) {
        clear = reach;
        reach *= 2;
      }

      let mut blocked: usize = reach.min(last - place + 1);

      while clear + 1 < blocked {
        let middle: usize = usize::midpoint(clear, blocked);

        if is_clear(middle) {
          clear = middle;
        } else {
          blocked = middle;
        }
      }

      place += clear;

      let Some(next) = locate(place) else {
        break;
      };

      at = next;

      if goal.is_none() || place < last {
        turns.push(PathTurn {
          level_vertex: nodes[place],
        });
      }
    }

    turns
  }
}
